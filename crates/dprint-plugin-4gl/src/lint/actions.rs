//! Convert analyzer mutations to minimal edits and reuse suppression actions.
use super::{byte_range, diagnostics::message, floor_boundary};
use crate::linter::RuleEntry;
use biome_analyze::{ActionFilter, AnalyzerAction, AnalyzerSignal, FixKind};
use biome_diagnostics::display::markup_to_string;
use biome_l4g_syntax::{L4gLanguage, L4gSyntaxToken};
use biome_plugin_sdk::types::{Action, ActionCategory, Applicability, ByteRange, TextEdit};
use biome_rowan::{NodeOrToken, SyntaxElement, SyntaxNode, TextRange, TextSize};
use std::collections::BTreeMap;

/// The edit an action makes, as one replacement of the smallest range of `text` it changes.
pub(super) fn action_edit(
  text: &str,
  action: &AnalyzerAction<L4gLanguage>,
) -> Option<(std::ops::Range<usize>, String)> {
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

/// Biome's mutation API emits LF and supplies no reason to its whole-file
/// comment hook. Adapt only the new comment, never the surrounding source.
#[derive(Clone, Copy)]
pub(super) struct CommentOptions<'a> {
  pub(super) reason: Option<&'a str>,
  pub(super) newline: &'static str,
}

impl CommentOptions<'_> {
  pub(super) fn tokens(
    self,
    root: &SyntaxNode<L4gLanguage>,
    span: TextRange,
    category: &str,
  ) -> Option<(L4gSyntaxToken, L4gSyntaxToken)> {
    biome_l4g_analyze::inline_suppression_tokens_with_newline(root, span, category, self.reason, self.newline)
  }

  /// Standalone comments share the next token's leading trivia. A direct
  /// insertion avoids rebuilding the entire block for every line.
  pub(super) fn standalone(self, text: &str, start: usize, category: &str) -> Option<String> {
    if text.as_bytes().get(start) != Some(&b'#') {
      return None;
    }
    let prefix = text[..start].strip_prefix('\u{feff}').unwrap_or(&text[..start]);
    let indent = prefix.rsplit(['\r', '\n']).next()?;
    if !indent.trim_matches([' ', '\t']).is_empty() {
      return None;
    }
    let reason = self.reason.unwrap_or("<explanation>");
    Some(format!("# biome-ignore {category}: {reason}{}{indent}", self.newline))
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
pub(super) fn same_line(text: &str, previous: TextSize, current: TextSize) -> bool {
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
pub(super) struct Suppressions {
  file: Option<Action>,
  inline: Option<InlineAction>,
}

pub(super) fn signal_actions(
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
  let start = usize::from(span.start());
  if let Some(mut insertion) = comments.standalone(text, start, category) {
    // Match the tree diff's minimal range when both comments start with "# ".
    let original = text[start..].split(['\r', '\n']).next()?;
    insertion.push_str(original);
    return text_edit(text, trim_edit(start, original, &insertion));
  }
  let (old, new) = comments.tokens(root, span, category)?;
  token_edit(text, &old, &new)
}

pub(super) fn token_edit(text: &str, old: &L4gSyntaxToken, new: &L4gSyntaxToken) -> Option<TextEdit> {
  text_edit(
    text,
    trim_edit(usize::from(old.text_range().start()), old.text(), new.text()),
  )
}

pub(super) fn text_edit(text: &str, (range, replacement): (std::ops::Range<usize>, String)) -> Option<TextEdit> {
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
