//! Text in, diagnostics out: the lint side of the plugin, in the JSON types of the Biome lint extension.
//!
//! [`lint_text`] parses a file and returns its syntax errors (category `parse`) and the diagnostics of the rules the
//! settings and the request select; [`fix_text`] applies fixes or suppression comments and lints the result. Both
//! keep the formatter's limits: a file over [`MAX_FILE_BYTES`] is an error, and cancellation is asked between the
//! phases (parse, analyze, each fix pass), not inside them. Offsets are UTF-8 byte offsets on character boundaries.

use crate::format_text::MAX_FILE_BYTES;
use crate::linter::{LinterSettings, RuleEntry, find_rule, rules};
use biome_analyze::{
  ActionFilter, AnalysisFilter, AnalyzerAction, AnalyzerDiagnostic, AnalyzerOptions, AnalyzerSignal, ControlFlow,
  FixKind, Never, RuleCategoriesBuilder, RuleFilter,
};
use biome_console::fmt::Display as MarkupDisplay;
use biome_console::markup;
use biome_diagnostics::advice::{Advices, Visit};
use biome_diagnostics::display::markup_to_string;
use biome_diagnostics::{Diagnostic as _, DiagnosticTags, Location, PrintDescription};
use biome_l4g_parser::parse_l4g;
use biome_l4g_syntax::{L4gLanguage, L4gRoot, L4gSyntaxToken};
use biome_plugin_sdk::types::{
  Action, ActionCategory, Advice, Analysis, AnalysisCategory, Applicability, ByteRange, CommandAdvice, Diagnostic,
  FixMode, FrameAdvice, GlobalKey, GroupAdvice, LeafAdvice, LintInfo, LintRequest, ListAdvice, LogAdvice, LogCategory,
  RuleInfo, Severity, Span, Tag, TextEdit,
};
use biome_rowan::{BatchMutation, NodeOrToken, SyntaxElement, SyntaxNode, TextRange, TextSize};
use dprint_core::configuration::{NewLineKind, resolve_new_line_kind};
use std::collections::BTreeMap;
use std::io;

/// The language identifier and the name Biome shows.
pub const LANGUAGE_ID: &str = "l4g";
pub const DISPLAY_NAME: &str = "Sage X3 4GL";

/// The guest memory an analysis call (`lint`, `fix_all`, `debug_tree`) needs per byte of input, and a formatting call:
/// the peak per byte of the densest code measured, so that a call the host's cap allows has the memory it needs.
/// CONTRIBUTING.md (Lint memory) has the measurements.
pub const MEMORY_PER_INPUT_BYTE: u32 = 220;
pub const FORMAT_MEMORY_PER_INPUT_BYTE: u32 = 330;

/// The size of the stack the module keeps in its linear memory: the Rust default for `wasm32-unknown-unknown`.
pub const SHADOW_STACK_BYTES: u32 = 1024 * 1024;

/// The most passes `fix_all` makes. Each pass applies every edit that does not touch another, so only edits on the
/// same token need another pass; the bound stops a fix that never settles.
const MAX_FIX_PASSES: usize = 32;

/// The static description of the language and its rules (`get_lint_info`).
pub fn lint_info() -> LintInfo {
  let version = env!("CARGO_PKG_VERSION");
  let rules = rules()
    .iter()
    .map(|rule| {
      let added = if rule.version == "next" { version } else { rule.version };
      let mut info = RuleInfo::new(rule.group, rule.name, severity(rule.severity), added, rule.summary())
        .with_recommended(rule.recommended)
        .with_fix(match rule.fix_kind {
          FixKind::None => biome_plugin_sdk::types::FixKind::None,
          FixKind::Safe => biome_plugin_sdk::types::FixKind::Safe,
          FixKind::Unsafe => biome_plugin_sdk::types::FixKind::Unsafe,
        });
      if let Some(link) = rule.category.link() {
        info = info.with_docs_link(link);
      }
      info
    })
    .collect();
  LintInfo::new(LANGUAGE_ID, DISPLAY_NAME)
    .with_rules(rules)
    .with_memory_per_input_byte(MEMORY_PER_INPUT_BYTE)
    .with_format_memory_per_input_byte(FORMAT_MEMORY_PER_INPUT_BYTE)
    .with_shadow_stack_bytes(SHADOW_STACK_BYTES)
    .with_report_url(concat!(env!("CARGO_PKG_REPOSITORY"), "/issues"))
    // Biome's `formatter.formatWithErrors` reaches the plugin's option of the same name when that is unset.
    // `trailingNewline` is left out: a boolean does not map onto the three values of `eofNewLine`.
    .with_global_keys(vec![GlobalKey::FormatWithErrors])
}

/// A file to analyze and what the host allows.
pub struct LintInput<'a> {
  pub text: &'a str,
  /// The path the host sent; rules read the file name.
  pub path: &'a str,
  pub settings: &'a LinterSettings,
  pub is_cancelled: &'a dyn Fn() -> bool,
}

impl LintInput<'_> {
  fn check(&self) -> Result<(), String> {
    if (self.is_cancelled)() {
      Err("the host cancelled the lint request".to_string())
    } else {
      Ok(())
    }
  }
}

fn check_size(text: &str) -> Result<(), String> {
  if text.len() > MAX_FILE_BYTES {
    return Err(format!(
      "the file is {} bytes; the plugin reads files of up to {MAX_FILE_BYTES} bytes ({} MiB)",
      text.len(),
      MAX_FILE_BYTES / (1024 * 1024)
    ));
  }
  Ok(())
}

/// The kinds of analysis the request asks for.
fn wants(request: &LintRequest, category: AnalysisCategory) -> bool {
  request.categories.is_empty() || request.categories.contains(&category)
}

struct SelectedRule {
  rule: &'static RuleEntry,
  severity: biome_diagnostics::Severity,
}

/// The rules to run: the enabled ones, or every one `only` names whatever its level, less those `skip` names.
fn selected_rules(settings: &LinterSettings, request: &LintRequest) -> Result<Vec<SelectedRule>, String> {
  if !wants(request, AnalysisCategory::Lint) {
    return Ok(Vec::new());
  }
  let only = selectors(&request.only)?;
  let skip = selectors(&request.skip)?;
  let matches = |selectors: &[(&str, Option<&str>)], rule: &RuleEntry| {
    selectors
      .iter()
      .any(|(group, name)| *group == rule.group && name.is_none_or(|name| name == rule.name))
  };
  Ok(
    rules()
      .iter()
      .filter(|rule| !matches(&skip, rule))
      .filter_map(|rule| {
        let severity = if only.is_empty() {
          settings.level(rule).severity(rule)?
        } else if matches(&only, rule) {
          settings.level(rule).severity(rule).unwrap_or(rule.severity)
        } else {
          return None;
        };
        Some(SelectedRule { rule, severity })
      })
      .collect(),
  )
}

/// Reads `<group>` and `<group>/<rule>` selectors; an unknown name is an error.
fn selectors(list: &[String]) -> Result<Vec<(&str, Option<&str>)>, String> {
  list
    .iter()
    .map(|selector| {
      let (group, name) = match selector.split_once('/') {
        Some((group, name)) => (group, Some(name)),
        None => (selector.as_str(), None),
      };
      let known = match name {
        Some(name) => find_rule(group, name).is_some(),
        None => rules().iter().any(|rule| rule.group == group),
      };
      if known {
        Ok((group, name))
      } else {
        Err(format!("no rule or group `{selector}` in this plugin"))
      }
    })
    .collect()
}

/// Runs `selected` over `root` and calls `on_signal` with each signal and the rule that emitted it (`None` for the
/// analyzer's own diagnostics about suppression comments).
fn run_rules(
  root: &L4gRoot,
  input: &LintInput<'_>,
  selected: &[SelectedRule],
  suppression_reason: Option<&str>,
  mut on_signal: impl FnMut(Option<&SelectedRule>, AnalyzerDiagnostic, &dyn AnalyzerSignal<L4gLanguage>),
) -> Result<(), String> {
  if selected.is_empty() {
    return Ok(());
  }
  let filters: Vec<RuleFilter<'static>> = selected
    .iter()
    .map(|enabled| RuleFilter::Rule(enabled.rule.group, enabled.rule.name))
    .collect();
  let options = AnalyzerOptions::default()
    .with_file_path(input.path)
    .with_suppression_reason(suppression_reason)
    .with_configuration(input.settings.analyzer.clone());
  let filter = AnalysisFilter {
    categories: RuleCategoriesBuilder::default().with_lint().build(),
    enabled_rules: Some(&filters),
    ..AnalysisFilter::default()
  };
  // Consecutive findings often belong to the same rule.
  let mut last_rule: Option<&SelectedRule> = None;
  let (_, errors) = biome_l4g_analyze::analyze(root, filter, &options, |signal| {
    let Some(diagnostic) = signal.diagnostic() else {
      return ControlFlow::<Never>::Continue(());
    };
    let rule = diagnostic.category().and_then(|category| {
      let name = category.name();
      if last_rule.is_none_or(|enabled| enabled.rule.category.name() != name) {
        last_rule = selected.iter().find(|enabled| enabled.rule.category.name() == name);
      }
      last_rule
    });
    on_signal(rule, diagnostic, signal);
    ControlFlow::<Never>::Continue(())
  });
  match errors.first() {
    Some(error) => Err(PrintDescription(error).to_string()),
    None => Ok(()),
  }
}

/// Lints `input.text` (`lint`, and `get_syntax_diagnostics` with only the `syntax` category).
pub fn lint_text(request: &LintRequest, input: &LintInput<'_>) -> Result<Analysis, String> {
  check_size(input.text)?;
  let selected = selected_rules(input.settings, request)?;
  lint_selected(request, input, &selected, &request.ranges, None)
}

/// Coalesce overlapping ranges once. Touching endpoints count, including empty ranges.
/// The common zero- and one-range requests need no allocation.
fn range_filter(ranges: &[ByteRange]) -> impl Fn(Option<ByteRange>) -> bool + '_ {
  let mut merged = Vec::new();
  if ranges.len() > 1 {
    merged.extend(ranges.iter().map(|r| (r.start(), r.end())));
    merged.sort_unstable();
    merged.dedup_by(|next, prev| {
      if next.0 > prev.1 {
        return false;
      }
      prev.1 = prev.1.max(next.1);
      true
    });
  }
  move |range| {
    range.is_none_or(|r| match ranges {
      [] => true,
      [only] => r.start() <= only.end() && only.start() <= r.end(),
      _ => {
        let index = merged.partition_point(|&(_, end)| end < r.start());
        merged.get(index).is_some_and(|&(start, _)| start <= r.end())
      }
    })
  }
}

#[test]
fn indexed_ranges_match_inclusive_intersection() {
  let ranges = [(20, 22), (5, 12), (3, 8), (4, 4), (12, 13), (16, 16), (3, 8)]
    .map(|(start, end)| ByteRange::new(start, end).unwrap());
  for count in 0..=ranges.len() {
    let ranges = &ranges[..count];
    let wanted = range_filter(ranges);
    assert!(wanted(None));
    for start in 0..=24 {
      for end in start..=24 {
        let expected = ranges.is_empty() || ranges.iter().any(|r| start <= r.end() && r.start() <= end);
        assert_eq!(wanted(ByteRange::new(start, end)), expected);
      }
    }
  }
}

/// A pass with edits will be reanalyzed. Otherwise its diagnostics are already final.
#[derive(Default)]
struct FixPass {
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
  fn suppress(
    &mut self,
    text: &str,
    root: &SyntaxNode<L4gLanguage>,
    span: TextRange,
    category: &'static str,
    comments: CommentOptions<'_>,
    ranged: bool,
  ) {
    let offset = span.start();
    let (old, new) = if let Some(last) = self.placements.get_mut(category)
      && same_line(text, last.offset, offset)
    {
      last.offset = offset;
      if ranged {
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
    if ranged {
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

fn lint_selected(
  request: &LintRequest,
  input: &LintInput<'_>,
  selected: &[SelectedRule],
  ranges: &[ByteRange],
  mut fixes: Option<&mut FixPass>,
) -> Result<Analysis, String> {
  let syntax = wants(request, AnalysisCategory::Syntax);
  let lint = wants(request, AnalysisCategory::Lint);
  if !syntax && !lint {
    return Ok(Analysis::new());
  }
  input.check()?;
  let parse = parse_l4g(input.text);
  input.check()?;
  let text = input.text;
  let wanted = range_filter(ranges);
  // Only the diagnostics the host keeps get actions; all are reported, so the host's count of the rest is right.
  let action_limit = request.max_diagnostics.map_or(usize::MAX, |limit| limit as usize);
  let mut diagnostics = Vec::new();
  if syntax {
    diagnostics.extend(parse.diagnostics().iter().filter_map(|diagnostic| {
      let range = diagnostic.span().map(|span| byte_range(text, span));
      if !wanted(range) {
        return None;
      }
      let mut converted =
        Diagnostic::new(Severity::Error, message(&PrintDescription(diagnostic).to_string())).with_category("parse");
      converted.range = range;
      Some(converted)
    }));
  }
  if lint {
    let mut suppressions = BTreeMap::new();
    let reason = request
      .suppression_reason
      .as_deref()
      .map(biome_l4g_analyze::single_line_reason);
    let comments = CommentOptions {
      reason: reason.as_deref(),
      newline: resolve_new_line_kind(text, NewLineKind::Auto),
    };
    let root = parse.syntax();
    run_rules(
      &parse.tree(),
      input,
      selected,
      comments.reason,
      |rule, diagnostic, signal| {
        // Rejected signals must neither build actions nor count against the host's action limit.
        let span = diagnostic.location().span;
        let range = span.map(|span| byte_range(text, span));
        if wanted(range) {
          if let Some(pass) = fixes.as_deref_mut() {
            if let Some(rule) = rule {
              pass.findings += 1;
              let mode = request.fix_mode.unwrap_or(FixMode::Safe);
              if mode == FixMode::Suppressions {
                if let Some(span) = span {
                  let category = rule.rule.category.name();
                  pass.suppress(text, &root, span, category, comments, !ranges.is_empty());
                }
              } else if let Some(edit) = rule_edit(text, signal, mode) {
                pass.edits.push(edit);
              }
            }
            if pass.batch.is_some() || !pass.edits.is_empty() {
              return;
            }
          }
          let with_actions = request.actions && diagnostics.len() < action_limit;
          let mut converted = convert_signal(text, rule, &diagnostic, range);
          if with_actions && let Some(rule) = rule {
            converted = converted.with_actions(signal_actions(
              text,
              rule.rule,
              signal,
              span,
              comments,
              &mut suppressions,
            ));
          }
          diagnostics.push(converted);
        }
      },
    )?;
    input.check()?;
  }
  Ok(
    Analysis::new()
      .with_diagnostics(diagnostics)
      .with_has_errors(parse.has_errors()),
  )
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
    let mut pass = FixPass::default();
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
    if pass.batch.is_none() && pass.edits.is_empty() {
      return Ok(((text != input.text).then(|| text.into_owned()), analysis));
    }
    let mut next_ranges = ranges.clone();
    let fixed = match pass.batch {
      Some(batch) => batch.commit().to_string(),
      None => apply(&text, pass.edits, &mut next_ranges)?,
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

/// The edit an action makes, as one replacement of the smallest range of `text` it changes.
fn action_edit(text: &str, action: &AnalyzerAction<L4gLanguage>) -> Option<(std::ops::Range<usize>, String)> {
  let old = action.mutation.root().tree_top();
  let tree = action.mutation.clone().commit();
  let (start, old_end, new_end) = changed_range(&old, &tree)?;
  if old_end > text.len() {
    return None;
  }
  let new_range = TextRange::new(TextSize::try_from(start).ok()?, TextSize::try_from(new_end).ok()?);
  let new = text_in(&tree, new_range);
  let old = text.get(start..old_end)?;
  Some(trim_edit(start, old, &new))
}

fn trim_edit(start: usize, old: &str, new: &str) -> (std::ops::Range<usize>, String) {
  // Trim what the old and new text share at both ends, on character boundaries.
  let prefix = old
    .char_indices()
    .zip(new.chars())
    .find(|((_, a), b)| a != b)
    .map_or(old.len().min(new.len()), |((index, _), _)| index);
  let prefix = floor_boundary(new, floor_boundary(old, prefix));
  let suffix = old[prefix..]
    .chars()
    .rev()
    .zip(new[prefix..].chars().rev())
    .take_while(|(a, b)| a == b)
    .map(|(a, _)| a.len_utf8())
    .sum::<usize>();
  let replacement = new[prefix..new.len() - suffix].to_string();
  (start + prefix..start + old.len() - suffix, replacement)
}

/// Where `new` differs from `old`: the start, and the end of the changed part in each. A mutation shares every
/// subtree it leaves alone, so the walk compares children by identity and descends only into the ones that changed;
/// asking the mutation for its text edit instead copies the whole text before the change, for every action.
fn changed_range(old: &SyntaxNode<L4gLanguage>, new: &SyntaxNode<L4gLanguage>) -> Option<(usize, usize, usize)> {
  let old_len = usize::from(old.text_range_with_trivia().len());
  let new_len = usize::from(new.text_range_with_trivia().len());
  // From the front, a child is unchanged when it is the same subtree at the same offset.
  let mut start = 0;
  let (mut a, mut b) = (old.clone(), new.clone());
  'front: loop {
    for (x, y) in a.children_with_tokens().zip(b.children_with_tokens()) {
      if x.key() == y.key() {
        start = usize::from(element_range(&x).end());
        continue;
      }
      if let (NodeOrToken::Node(x), NodeOrToken::Node(y)) = (x, y)
        && x.kind() == y.kind()
      {
        (a, b) = (x, y);
        continue 'front;
      }
      break;
    }
    break;
  }
  // From the back, the same subtree at the same distance from the end; never past the front's part.
  let limit = old_len.min(new_len).checked_sub(start)?;
  let mut tail = 0;
  let (mut a, mut b) = (old.clone(), new.clone());
  'back: loop {
    let backwards = |node: &SyntaxNode<L4gLanguage>| {
      std::iter::successors(node.last_child_or_token(), SyntaxElement::prev_sibling_or_token)
    };
    for (x, y) in backwards(&a).zip(backwards(&b)) {
      if x.clone().detach().key() == y.clone().detach().key() {
        tail = old_len - usize::from(element_range(&x).start());
        if tail >= limit {
          break 'back;
        }
        continue;
      }
      if let (NodeOrToken::Node(x), NodeOrToken::Node(y)) = (x, y)
        && x.kind() == y.kind()
      {
        (a, b) = (x, y);
        continue 'back;
      }
      break;
    }
    break;
  }
  let tail = tail.min(limit);
  Some((start, old_len - tail, new_len - tail))
}

fn element_range(element: &SyntaxElement<L4gLanguage>) -> TextRange {
  match element {
    NodeOrToken::Node(node) => node.text_range_with_trivia(),
    NodeOrToken::Token(token) => token.text_range(),
  }
}

/// The text of `range` in `tree`, read from the smallest element that covers it rather than from the whole tree.
fn text_in(tree: &SyntaxNode<L4gLanguage>, range: TextRange) -> String {
  let (element_range, element_text) = match tree.covering_element(range) {
    NodeOrToken::Node(node) => (node.text_range_with_trivia(), node.text_with_trivia().to_string()),
    NodeOrToken::Token(token) => (token.text_range(), token.text().to_string()),
  };
  if element_range.contains_range(range) {
    let start = usize::from(range.start() - element_range.start());
    let end = usize::from(range.end() - element_range.start());
    if let Some(text) = element_text.get(start..end) {
      return text.to_string();
    }
  }
  tree.text_with_trivia().slice(range).to_string()
}

fn floor_boundary(text: &str, mut index: usize) -> usize {
  index = index.min(text.len());
  while !text.is_char_boundary(index) {
    index -= 1;
  }
  index
}

fn ceil_boundary(text: &str, mut index: usize) -> usize {
  index = index.min(text.len());
  while !text.is_char_boundary(index) {
    index += 1;
  }
  index
}

/// `range` clamped to the text and widened to character boundaries.
fn byte_range(text: &str, range: TextRange) -> ByteRange {
  let start = floor_boundary(text, usize::from(range.start()));
  let end = ceil_boundary(text, usize::from(range.end()).max(start));
  // The text is at most 4 MiB, so every offset fits a `u32`.
  let offset = |index: usize| u32::try_from(index).unwrap_or(u32::MAX);
  ByteRange::new(offset(start), offset(end)).unwrap_or_default()
}

/// A message on one line, as the extension requires.
fn message(text: &str) -> Vec<Span> {
  vec![Span::plain(text.split_whitespace().collect::<Vec<_>>().join(" "))]
}

fn severity(severity: biome_diagnostics::Severity) -> Severity {
  match severity {
    biome_diagnostics::Severity::Hint => Severity::Hint,
    biome_diagnostics::Severity::Information => Severity::Information,
    biome_diagnostics::Severity::Warning => Severity::Warning,
    biome_diagnostics::Severity::Error => Severity::Error,
    biome_diagnostics::Severity::Fatal => Severity::Fatal,
  }
}

/// The diagnostic of a signal with its advices, and its actions when the request asks for them.
fn convert_signal(
  text: &str,
  rule: Option<&SelectedRule>,
  diagnostic: &AnalyzerDiagnostic,
  range: Option<ByteRange>,
) -> Diagnostic {
  let level = rule.map_or_else(|| diagnostic.severity(), |rule| rule.severity);
  let mut converted = Diagnostic::new(severity(level), message(&PrintDescription(diagnostic).to_string()));
  if let Some(rule) = rule {
    converted = converted.with_category(rule.rule.category.name());
    if let Some(link) = rule.rule.category.link() {
      converted = converted.with_link(link);
    }
  } else if let Some(category) = diagnostic.category() {
    // The analyzer's own diagnostics about suppression comments (`suppressions/unused`, `suppressions/parse`, …):
    // the host reads a diagnostic without a category at error severity as a syntax error.
    converted = converted.with_category(category.name());
  }
  converted.range = range;
  let mut advices = AdviceCollector::new(text);
  // An advice that cannot be read is left out; the diagnostic itself still counts.
  let _ = diagnostic.advices(&mut advices);
  converted = converted.with_advices(advices.advices);
  let tags = diagnostic.tags();
  let mut converted_tags = Vec::new();
  for (tag, converted_tag) in [
    (DiagnosticTags::FIXABLE, Tag::Fixable),
    (DiagnosticTags::INTERNAL, Tag::Internal),
    (DiagnosticTags::UNNECESSARY_CODE, Tag::UnnecessaryCode),
    (DiagnosticTags::DEPRECATED_CODE, Tag::DeprecatedCode),
    (DiagnosticTags::VERBOSE, Tag::Verbose),
  ] {
    if tags.contains(tag) {
      converted_tags.push(converted_tag);
    }
  }
  if !converted_tags.is_empty() {
    converted = converted.with_tags(converted_tags);
  }
  converted
}

/// Biome's mutation API emits LF and supplies no reason to its whole-file
/// comment hook. Adapt only the new comment, never the surrounding source.
#[derive(Clone, Copy)]
struct CommentOptions<'a> {
  reason: Option<&'a str>,
  newline: &'static str,
}

impl CommentOptions<'_> {
  fn tokens(
    self,
    root: &SyntaxNode<L4gLanguage>,
    span: TextRange,
    category: &str,
  ) -> Option<(L4gSyntaxToken, L4gSyntaxToken)> {
    biome_l4g_analyze::inline_suppression_tokens_with_newline(root, span, category, self.reason, self.newline)
  }

  fn normalize(self, edit: &mut TextEdit, file: bool) {
    if file && let Some(reason) = self.reason {
      edit.replacement = edit.replacement.replacen("<explanation>", reason, 1);
    }
    if self.newline == "\r\n" {
      edit.replacement = edit.replacement.replace('\n', "\r\n");
    }
  }
}

/// Compare consecutive offsets so a long declaration is scanned only once.
/// Out-of-order findings fall back to computing placement from the tree.
fn same_line(text: &str, previous: TextSize, current: TextSize) -> bool {
  text
    .get(usize::from(previous)..usize::from(current))
    .is_some_and(|between| !between.contains(['\r', '\n']))
}

struct InlineAction {
  root: SyntaxNode<L4gLanguage>,
  offset: TextSize,
  action: Action,
}

/// Per rule and request. Findings on the same line share both actions.
#[derive(Default)]
struct Suppressions {
  file: Option<Action>,
  inline: Option<InlineAction>,
}

fn signal_actions(
  text: &str,
  rule: &RuleEntry,
  signal: &dyn AnalyzerSignal<L4gLanguage>,
  span: Option<TextRange>,
  comments: CommentOptions<'_>,
  suppressions: &mut BTreeMap<&'static str, Suppressions>,
) -> Vec<Action> {
  let category = rule.category.name();
  let cached = suppressions.entry(category).or_default();
  let mut filter = ActionFilter::all();
  if cached.file.is_some() {
    filter.0.remove(ActionFilter::toplevel_suppression().0);
  }
  let inline = cached.inline.as_mut().and_then(|last| {
    let span = span?;
    if !same_line(text, last.offset, span.start()) {
      let edit = inline_edit(text, &last.root, span, category, comments)?;
      last.action.edits.clear();
      last.action.edits.push(edit);
    }
    last.offset = span.start();
    Some(last.action.clone())
  });
  if inline.is_some() {
    filter.0.remove(ActionFilter::inline_suppression().0);
  }
  if matches!(rule.fix_kind, FixKind::None) {
    filter.0.remove(ActionFilter::rule_fix().0);
  }
  let mut actions = Vec::with_capacity(2);
  if filter.has_actions() {
    for action in signal.actions(filter) {
      let Some(converted) = convert_action(text, rule, &action, span, comments) else {
        continue;
      };
      if action.is_top_level_suppression() {
        cached.file = Some(converted);
      } else {
        if action.is_inline_suppression()
          && let Some(span) = span
        {
          cached.inline = Some(InlineAction {
            root: action.mutation.root().clone(),
            offset: span.start(),
            action: converted.clone(),
          });
        }
        actions.push(converted);
      }
    }
  }
  // Biome orders actions as rule fix, inline suppression, then whole-file suppression.
  actions.extend(inline);
  actions.extend(cached.file.iter().cloned());
  // Compare the optimized result with a fresh mutation for every action in tests.
  // Omitting the span forces the general tree diff even for inline suppressions.
  #[cfg(test)]
  assert_eq!(
    actions,
    signal
      .actions(ActionFilter::all())
      .filter_map(|action| convert_action(text, rule, &action, None, comments))
      .collect::<Vec<_>>()
  );
  actions
}

fn inline_edit(
  text: &str,
  root: &SyntaxNode<L4gLanguage>,
  span: TextRange,
  category: &str,
  comments: CommentOptions<'_>,
) -> Option<TextEdit> {
  let (old, new) = comments.tokens(root, span, category)?;
  token_edit(text, &old, &new)
}

fn token_edit(text: &str, old: &L4gSyntaxToken, new: &L4gSyntaxToken) -> Option<TextEdit> {
  text_edit(
    text,
    trim_edit(usize::from(old.text_range().start()), old.text(), new.text()),
  )
}

fn text_edit(text: &str, (range, replacement): (std::ops::Range<usize>, String)) -> Option<TextEdit> {
  let range = TextRange::new(
    TextSize::try_from(range.start).ok()?,
    TextSize::try_from(range.end).ok()?,
  );
  Some(TextEdit::new(byte_range(text, range), replacement))
}

fn convert_action(
  text: &str,
  rule: &RuleEntry,
  action: &AnalyzerAction<L4gLanguage>,
  span: Option<TextRange>,
  comments: CommentOptions<'_>,
) -> Option<Action> {
  let kind = if action.is_inline_suppression() {
    "quickFix.suppressRule.inline"
  } else if action.is_top_level_suppression() {
    "quickFix.suppressRule.topLevel"
  } else {
    "quickFix"
  };
  let applicability = match action.applicability {
    biome_diagnostics::Applicability::Always => Applicability::Always,
    biome_diagnostics::Applicability::MaybeIncorrect => Applicability::MaybeIncorrect,
  };
  let inline = if action.is_inline_suppression() {
    span.and_then(|range| inline_edit(text, action.mutation.root(), range, rule.category.name(), comments))
  } else {
    None
  };
  let edit = match inline {
    Some(edit) => edit,
    None => {
      let mut edit = text_edit(text, action_edit(text, action)?)?;
      // Biome inserts a whole-file suppression before the first token.
      // A UTF-8 BOM is a token in this grammar and must remain at byte zero.
      if action.is_top_level_suppression() && text.starts_with('\u{feff}') && edit.range == ByteRange::default() {
        let bom_len = '\u{feff}'.len_utf8() as u32;
        edit.range = ByteRange::new(bom_len, bom_len)?;
      }
      if action.is_suppression() {
        comments.normalize(&mut edit, action.is_top_level_suppression());
      }
      edit
    }
  };
  let title = markup_to_string(&action.message).unwrap_or_default();
  Some(
    Action::new(ActionCategory::new(kind), applicability, message(&title), vec![edit])
      .with_rule(format!("{}/{}", rule.group, rule.name)),
  )
}

/// Collects the advices of a diagnostic in the extension's form. A diff or code suggestion is left out: the actions
/// carry the edits.
struct AdviceCollector<'a> {
  text: &'a str,
  advices: Vec<Advice>,
}

impl<'a> AdviceCollector<'a> {
  fn new(text: &'a str) -> Self {
    Self {
      text,
      advices: Vec::new(),
    }
  }
}

fn plain(text: &dyn MarkupDisplay) -> String {
  markup_to_string(&markup! { {text} }.to_owned()).unwrap_or_default()
}

impl Visit for AdviceCollector<'_> {
  fn record_log(&mut self, category: biome_diagnostics::LogCategory, text: &dyn MarkupDisplay) -> io::Result<()> {
    let category = match category {
      biome_diagnostics::LogCategory::None => LogCategory::None,
      biome_diagnostics::LogCategory::Info => LogCategory::Info,
      biome_diagnostics::LogCategory::Warn => LogCategory::Warn,
      biome_diagnostics::LogCategory::Error => LogCategory::Error,
    };
    self
      .advices
      .push(Advice::Log(LogAdvice::new(category, message(&plain(text)))));
    Ok(())
  }

  fn record_list(&mut self, list: &[&dyn MarkupDisplay]) -> io::Result<()> {
    let items = list.iter().map(|item| message(&plain(*item))).collect();
    self.advices.push(Advice::List(ListAdvice::new(items)));
    Ok(())
  }

  fn record_frame(&mut self, location: Location<'_>) -> io::Result<()> {
    if let Some(span) = location.span {
      self
        .advices
        .push(Advice::Frame(FrameAdvice::new(byte_range(self.text, span))));
    }
    Ok(())
  }

  fn record_command(&mut self, command: &str) -> io::Result<()> {
    self.advices.push(Advice::Command(CommandAdvice::new(command)));
    Ok(())
  }

  fn record_group(&mut self, title: &dyn MarkupDisplay, advice: &dyn Advices) -> io::Result<()> {
    let mut inner = AdviceCollector::new(self.text);
    advice.record(&mut inner)?;
    let leaves = inner
      .advices
      .into_iter()
      .filter_map(|advice| match advice {
        Advice::Log(log) => Some(LeafAdvice::Log(log)),
        Advice::List(list) => Some(LeafAdvice::List(list)),
        Advice::Frame(frame) => Some(LeafAdvice::Frame(frame)),
        Advice::Command(command) => Some(LeafAdvice::Command(command)),
        Advice::Diff(diff) => Some(LeafAdvice::Diff(diff)),
        Advice::Group(_) => None,
      })
      .collect();
    self
      .advices
      .push(Advice::Group(GroupAdvice::new(message(&plain(title)), leaves)));
    Ok(())
  }
}

/// The syntax tree as text, as the parser's spec tests print it (`debug_tree`).
pub fn debug_tree(input: &LintInput<'_>) -> Result<String, String> {
  check_size(input.text)?;
  input.check()?;
  let parse = parse_l4g(input.text);
  Ok(format!("{:#?}", parse.syntax()))
}
