//! Map Biome diagnostics and advice to the plugin protocol.
use super::{SelectedRule, byte_range};
use biome_analyze::AnalyzerDiagnostic;
use biome_console::{fmt::Display as MarkupDisplay, markup};
use biome_diagnostics::{
  Diagnostic as _, DiagnosticTags, Location, PrintDescription,
  advice::{Advices, Visit},
  display::markup_to_string,
};
use biome_plugin_sdk::types::{
  Advice, ByteRange, CommandAdvice, Diagnostic, FrameAdvice, GroupAdvice, LeafAdvice, ListAdvice, LogAdvice,
  LogCategory, Severity, Span, Tag,
};
use std::io;

/// A message on one line, as the extension requires.
pub(super) fn message(mut text: String) -> Vec<Span> {
  // Most descriptions already use single spaces. Reuse their allocation.
  let mut after_space = true;
  for ch in text.chars() {
    if ch.is_whitespace() && (after_space || ch != ' ') {
      return vec![Span::plain(text.split_whitespace().collect::<Vec<_>>().join(" "))];
    }
    after_space = ch == ' ';
  }
  if after_space {
    text.pop();
  }
  vec![Span::plain(text)]
}

#[test]
fn messages_match_whitespace_normalization() {
  for left in ["", " ", "  ", "é", "a ", "a  ", "\t", "\u{a0}"] {
    for right in ["", " ", "  ", "b", " b", "β ", "\r\n", "\u{2003}c"] {
      let text = format!("{left}{right}");
      let expected = text.split_whitespace().collect::<Vec<_>>().join(" ");
      assert_eq!(message(text), [Span::plain(expected)]);
    }
  }
}

pub(super) fn severity(severity: biome_diagnostics::Severity) -> Severity {
  match severity {
    biome_diagnostics::Severity::Hint => Severity::Hint,
    biome_diagnostics::Severity::Information => Severity::Information,
    biome_diagnostics::Severity::Warning => Severity::Warning,
    biome_diagnostics::Severity::Error => Severity::Error,
    biome_diagnostics::Severity::Fatal => Severity::Fatal,
  }
}

/// The diagnostic of a signal with its advices, and its actions when the request asks for them.
pub(super) fn convert_signal(
  text: &str,
  rule: Option<&SelectedRule>,
  diagnostic: &AnalyzerDiagnostic,
  range: Option<ByteRange>,
) -> Diagnostic {
  let level = rule.map_or_else(|| diagnostic.severity(), |rule| rule.severity);
  let mut converted = Diagnostic::new(severity(level), message(PrintDescription(diagnostic).to_string()));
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
      .push(Advice::Log(LogAdvice::new(category, message(plain(text)))));
    Ok(())
  }

  fn record_list(&mut self, list: &[&dyn MarkupDisplay]) -> io::Result<()> {
    let items = list.iter().map(|item| message(plain(*item))).collect();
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
      .push(Advice::Group(GroupAdvice::new(message(plain(title)), leaves)));
    Ok(())
  }
}
