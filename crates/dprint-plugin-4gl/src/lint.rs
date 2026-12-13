//! Text in, diagnostics out: the lint side of the plugin, in the JSON types of the Biome lint extension.
//!
//! [`lint_text`] parses a file and returns its syntax errors (category `parse`) and the diagnostics of the rules the
//! settings and the request select; [`fix_text`] applies fixes or suppression comments and lints the result. Both
//! keep the formatter's limits: a file over [`MAX_FILE_BYTES`] is an error, and cancellation is asked between the
//! phases (parse, analyze, each fix pass), not inside them. Offsets are UTF-8 byte offsets on character boundaries.

mod actions;
mod diagnostics;
pub(crate) mod fixes;
use crate::format_text::MAX_FILE_BYTES;
use crate::linter::{LinterSettings, RuleEntry, find_rule, rules};
use actions::{CommentOptions, signal_actions};
use biome_analyze::{
  AnalysisFilter, AnalyzerDiagnostic, AnalyzerOptions, AnalyzerSignal, ControlFlow, FixKind, RuleCategoriesBuilder,
  RuleFilter,
};
use biome_diagnostics::{Diagnostic as _, PrintDescription};
use biome_l4g_parser::parse_l4g;
use biome_l4g_syntax::{L4gLanguage, L4gRoot};
use biome_plugin_sdk::types::{
  Analysis, AnalysisCategory, ByteRange, Diagnostic, GlobalKey, LintInfo, LintRequest, RuleInfo, Severity,
};
use biome_rowan::TextRange;
use diagnostics::{convert_signal, message, severity};
use dprint_core::configuration::{NewLineKind, resolve_new_line_kind};
use fixes::FixPass;
pub use fixes::fix_text;
use std::collections::BTreeMap;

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
  mut on_signal: impl FnMut(Option<&SelectedRule>, AnalyzerDiagnostic, &dyn AnalyzerSignal<L4gLanguage>) -> ControlFlow<()>,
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
      return ControlFlow::Continue(());
    };
    let rule = diagnostic.category().and_then(|category| {
      let name = category.name();
      if last_rule.is_none_or(|enabled| enabled.rule.category.name() != name) {
        last_rule = selected.iter().find(|enabled| enabled.rule.category.name() == name);
      }
      last_rule
    });
    on_signal(rule, diagnostic, signal)
  });
  match errors.first() {
    Some(error) => Err(PrintDescription(error).to_string()),
    None => Ok(()),
  }
}

/// Lints `input.text` for the requested categories.
pub fn lint_text(request: &LintRequest, input: &LintInput<'_>) -> Result<Analysis, String> {
  lint_with_limit(request, input, usize::MAX)
}

// The SDK truncates host responses. Native callers can still request all findings with limited actions.
pub(crate) fn lint_with_limit(request: &LintRequest, input: &LintInput<'_>, limit: usize) -> Result<Analysis, String> {
  check_size(input.text)?;
  let selected = selected_rules(input.settings, request)?;
  lint_selected(request, input, &selected, &request.ranges, None, limit)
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

fn lint_selected(
  request: &LintRequest,
  input: &LintInput<'_>,
  selected: &[SelectedRule],
  ranges: &[ByteRange],
  mut fixes: Option<&mut FixPass>,
  limit: usize,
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
  let action_limit = request.max_diagnostics.map_or(usize::MAX, |limit| limit as usize);
  let mut diagnostics = Vec::new();
  if syntax {
    // Native callers also cap plain whole-file syntax requests.
    let syntax_limit = if request.categories == [AnalysisCategory::Syntax]
      && ranges.is_empty()
      && request.only.is_empty()
      && request.skip.is_empty()
      && !request.actions
      && request.suppression_reason.is_none()
      && request.fix_mode.is_none()
      && fixes.is_none()
    {
      action_limit
    } else {
      limit
    };
    diagnostics.extend(
      parse
        .diagnostics()
        .iter()
        .filter_map(|diagnostic| {
          let range = diagnostic.span().map(|span| byte_range(text, span));
          if !wanted(range) {
            return None;
          }
          let mut converted =
            Diagnostic::new(Severity::Error, message(PrintDescription(diagnostic).to_string())).with_category("parse");
          converted.range = range;
          Some(converted)
        })
        .take(syntax_limit),
    );
  }
  // A fix pass must visit every finding, even when the host wants no diagnostics.
  if lint && (fixes.is_some() || diagnostics.len() < limit) {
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
              pass.record(text, &root, rule, signal, span, comments);
            }
            if pass.has_edits() || diagnostics.len() >= limit {
              return ControlFlow::Continue(());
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
          if fixes.is_none() && diagnostics.len() == limit {
            return ControlFlow::Break(());
          }
        }
        ControlFlow::Continue(())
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

/// The syntax tree as text, as the parser's spec tests print it (`debug_tree`).
pub fn debug_tree(input: &LintInput<'_>) -> Result<String, String> {
  check_size(input.text)?;
  input.check()?;
  let parse = parse_l4g(input.text);
  input.check()?;
  render_tree(parse.syntax()).map_err(|_| "could not allocate the syntax tree output".to_string())
}

// Rowan's alternate Debug writes two spaces per level per slot. Keep that layout,
// but write the indentation in one go and leave node and token text to Rowan.
fn render_tree(root: biome_l4g_syntax::L4gSyntaxNode) -> Result<String, std::fmt::Error> {
  use biome_rowan::SyntaxSlot;
  use std::fmt::{self, Write};

  struct Output(String);
  impl Write for Output {
    fn write_str(&mut self, text: &str) -> fmt::Result {
      self.0.try_reserve(text.len()).map_err(|_| fmt::Error)?;
      self.0.push_str(text);
      Ok(())
    }
  }

  let mut out = Output(String::new());
  out.0.try_reserve(512).map_err(|_| fmt::Error)?;
  writeln!(out, "{}: {root:?}", root.index())?;
  let mut stack = Vec::with_capacity(8);
  stack.push(root.slots());
  let mut indent = String::with_capacity(16);
  indent.push_str("  ");
  while let Some(slots) = stack.last_mut() {
    let Some(slot) = slots.next() else {
      stack.pop();
      indent.truncate(stack.len() * 2);
      continue;
    };
    out.write_str(&indent)?;
    match slot {
      SyntaxSlot::Node(node) => {
        writeln!(out, "{}: {node:?}", node.index())?;
        stack.push(node.slots());
        indent.push_str("  ");
      }
      SyntaxSlot::Token(token) => writeln!(out, "{}: {token:?}", token.index())?,
      SyntaxSlot::Empty { index } => writeln!(out, "{index}: (empty)")?,
    }
  }
  Ok(out.0)
}

#[test]
fn debug_output_matches_rowan_including_empty_slots() {
  let deep = format!("X={}1{}\n", "(".repeat(150), ")".repeat(150));
  for source in ["", "Subprog A(\n", "# é\r\nX = 1 # note\r\n", &deep] {
    let root = parse_l4g(source).syntax();
    let expected = format!("{root:#?}");
    assert_eq!(render_tree(root).unwrap(), expected);
  }
}
