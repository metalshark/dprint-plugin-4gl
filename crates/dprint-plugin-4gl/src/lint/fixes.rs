//! Apply fixes and suppression comments across successive analysis passes.
use super::{
  LintInput, MAX_FILE_BYTES, SelectedRule,
  actions::{CommentOptions, action_edit, same_line, text_edit, token_edit},
  check_size, lint_selected, selected_rules,
};
use biome_analyze::{ActionFilter, AnalyzerSignal, FixKind};
use biome_l4g_syntax::{L4gLanguage, L4gSyntaxToken};
use biome_plugin_sdk::types::{Analysis, ByteRange, FixMode, LintRequest, TextEdit};
use biome_rowan::{BatchMutation, SyntaxNode, TextRange, TextSize};
use std::collections::BTreeMap;

/// The most passes `fix_all` makes. Each pass applies every edit that does not touch another, so only edits on the
/// same token need another pass; the bound stops a fix that never settles.
const MAX_FIX_PASSES: usize = 32;

/// A pass with edits will be reanalyzed. Otherwise its diagnostics are already final.
pub(super) struct FixPass {
  mode: FixMode,
  ranged: bool,
  batch: Option<BatchMutation<L4gLanguage>>,
  placements: BTreeMap<&'static str, Placement>,
  edits: Vec<TextEdit>,
  findings: usize,
}

struct Placement {
  offset: TextSize,
  old: L4gSyntaxToken,
  new: L4gSyntaxToken,
}

impl FixPass {
  pub(super) fn has_edits(&self) -> bool {
    self.batch.is_some() || !self.edits.is_empty()
  }

  pub(super) fn record(
    &mut self,
    text: &str,
    root: &SyntaxNode<L4gLanguage>,
    rule: &SelectedRule,
    signal: &dyn AnalyzerSignal<L4gLanguage>,
    span: Option<TextRange>,
    comments: CommentOptions<'_>,
  ) {
    self.findings += 1;
    let mode = self.mode;
    if mode == FixMode::Suppressions {
      if let Some(span) = span {
        let category = rule.rule.category.name();
        self.suppress(text, root, span, category, comments);
      }
    } else if let Some(edit) = rule_edit(text, signal, mode) {
      self.edits.push(edit);
    }
  }

  fn suppress(
    &mut self,
    text: &str,
    root: &SyntaxNode<L4gLanguage>,
    span: TextRange,
    category: &'static str,
    comments: CommentOptions<'_>,
  ) {
    let offset = span.start();
    // Standalone comments share the next token's leading trivia. Editing that
    // token per finding would copy the whole block and lose all but one edit.
    // Keep the first placement on the normal path for collision ordering.
    // Insert subsequent lines directly without rebuilding that token.
    let start = usize::from(offset);
    if text.as_bytes().get(start) == Some(&b'#')
      && let Some(last) = self.placements.get_mut(category)
      && !same_line(text, last.offset, offset)
    {
      let prefix = &text[..start];
      let indent = prefix.rsplit(['\r', '\n']).next().unwrap_or_default();
      let indent = if indent.len() == start {
        indent.trim_start_matches('\u{feff}')
      } else {
        indent
      };
      if indent.trim_matches([' ', '\t']).is_empty() {
        last.offset = offset;
        let reason = comments.reason.unwrap_or("<explanation>");
        let replacement = format!("# biome-ignore {category}: {reason}{}{indent}", comments.newline);
        if let Some(edit) = text_edit(text, (start..start, replacement)) {
          self.edits.push(edit);
        }
        return;
      }
    }
    let (old, new) = if let Some(last) = self.placements.get_mut(category)
      && same_line(text, last.offset, offset)
    {
      last.offset = offset;
      if self.ranged {
        return;
      }
      // BatchMutation uses every entry to order collisions between rules.
      // Reuse the tokens but keep the original number and order of entries.
      (last.old.clone(), last.new.clone())
    } else {
      let Some((old, new)) = comments.tokens(root, span, category) else {
        return;
      };
      self.placements.insert(
        category,
        Placement {
          offset,
          old: old.clone(),
          new: new.clone(),
        },
      );
      (old, new)
    };
    if self.ranged {
      if let Some(edit) = token_edit(text, &old, &new) {
        self.edits.push(edit);
      }
    } else {
      self
        .batch
        .get_or_insert_with(|| BatchMutation::new(root.clone()))
        .replace_token_discard_trivia(old, new);
    }
  }
}

fn rule_edit(text: &str, signal: &dyn AnalyzerSignal<L4gLanguage>, mode: FixMode) -> Option<TextEdit> {
  let action = signal.actions(ActionFilter::rule_fix()).find(|action| {
    !action.is_suppression()
      && (mode == FixMode::SafeAndUnsafe || action.applicability == biome_diagnostics::Applicability::Always)
  })?;
  text_edit(text, action_edit(text, &action)?)
}

/// Applies the fixes the request's fix mode selects (`fix_all`): safe fixes, safe and unsafe fixes, or one
/// suppression comment for each diagnostic. Returns the fixed text, `None` when nothing changed, and the analysis of
/// the result.
pub fn fix_text(request: &LintRequest, input: &LintInput<'_>) -> Result<(Option<String>, Analysis), String> {
  check_size(input.text)?;
  let mode = request.fix_mode.unwrap_or(FixMode::Safe);
  let selected = selected_rules(input.settings, request)?;
  // Suppressions are available even when none of the selected rules declares a fix.
  if mode != FixMode::Suppressions
    && selected
      .iter()
      .all(|enabled| matches!(enabled.rule.fix_kind, FixKind::None))
  {
    return Ok((None, lint_selected(request, input, &selected, &request.ranges, None)?));
  }
  let mut text = std::borrow::Cow::Borrowed(input.text);
  let mut ranges = request.ranges.clone();
  let mut previous = None;
  for _ in 0..MAX_FIX_PASSES {
    let mut pass = FixPass {
      mode,
      ranged: !ranges.is_empty(),
      batch: None,
      placements: BTreeMap::new(),
      edits: Vec::new(),
      findings: 0,
    };
    let analysis = lint_selected(
      request,
      &LintInput { text: &text, ..*input },
      &selected,
      &ranges,
      Some(&mut pass),
    )?;
    // Roll back comments that did not silence a finding, including the range shifts.
    if let Some((before, original, old_ranges)) = previous.take()
      && pass.findings >= before
    {
      text = original;
      ranges = old_ranges;
      break;
    }
    if !pass.has_edits() {
      return Ok(((text != input.text).then(|| text.into_owned()), analysis));
    }
    let mut next_ranges = ranges.clone();
    // When both kinds occur, settle the comment lines first. The next pass
    // re-resolves token mutations against the updated source.
    let fixed = match pass.batch {
      Some(batch) if pass.edits.is_empty() => batch.commit().to_string(),
      _ => apply(&text, pass.edits, &mut next_ranges)?,
    };
    check_size(&fixed)?;
    if fixed == text {
      break;
    }
    if mode == FixMode::Suppressions {
      previous = Some((pass.findings, text, ranges));
    }
    text = std::borrow::Cow::Owned(fixed);
    ranges = next_ranges;
  }
  let analysis = lint_selected(request, &LintInput { text: &text, ..*input }, &selected, &ranges, None)?;
  Ok(((text != input.text).then(|| text.into_owned()), analysis))
}

/// Apply disjoint edits in source order. A collision waits for the next pass.
fn apply(text: &str, mut edits: Vec<TextEdit>, ranges: &mut [ByteRange]) -> Result<String, String> {
  edits.sort_by_key(|edit| (edit.range.start(), edit.range.end()));
  let mut output = String::with_capacity(text.len());
  let mut position = 0;
  let mut shifts = Vec::new();
  for edit in edits {
    let start = edit.range.start() as usize;
    let end = edit.range.end() as usize;
    if (position > 0 || !output.is_empty()) && start <= position {
      continue;
    }
    output.push_str(&text[position..start]);
    if output.len().saturating_add(edit.replacement.len()) > MAX_FILE_BYTES {
      return Err(format!(
        "the fixes would exceed the {MAX_FILE_BYTES} bytes the plugin reads"
      ));
    }
    output.push_str(&edit.replacement);
    position = end;
    if !ranges.is_empty() {
      shifts.push((start, end, output.len()));
    }
  }
  output.push_str(&text[position..]);

  // Follow the original source across insertions. Map offsets inside a
  // replacement to its end. Each lookup takes logarithmic time.
  let shifted = |offset: u32| {
    let offset = offset as usize;
    let n = shifts.partition_point(|&(start, _, _)| start <= offset);
    let mapped = match shifts[..n].last() {
      Some(&(_, end, after)) => after.saturating_add(offset.saturating_sub(end)),
      None => offset,
    };
    u32::try_from(mapped).unwrap_or(u32::MAX)
  };
  for range in ranges {
    *range = ByteRange::new(shifted(range.start()), shifted(range.end())).unwrap_or_default();
  }
  Ok(output)
}
