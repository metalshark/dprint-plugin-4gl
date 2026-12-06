//! dprint configuration for the 4GL formatter.
//!
//! dprint gives a plugin its own section of `dprint.json` plus the global keys the user set. The four dprint
//! globals keep dprint's names (`lineWidth`, `indentWidth`, `useTabs`, `newLineKind`) and the other keys are the
//! plugin's own (`keywordCase`, `eofNewLine`, `ignoreNodeCommentText` and the rest, as in dprint's plugins).
//!
//! The formatter crate owns the layout option types, their names and their defaults. [`Configuration`] holds its
//! `L4gFormatOptions` plus the three keys that are this host's policy, not layout: `newLineKind` and `eofNewLine`
//! (which depend on the file, so [`crate::format_text()`] settles them per file into the formatter's concrete
//! `LineEnding` and `TrailingNewline`) and `formatWithErrors` (whether a file with parse errors is formatted at
//! all). A global key counts only when the user set it; otherwise dprint's recommended value applies, as in dprint's
//! own plugins. A key in the plugin section wins over the global one.
//!
//! The three ignore comment words are the plugin's policy: it checks them here, and the formatter only matches
//! the words it is given.

use crate::linter::{LINTER_KEY, LinterSettings, parse_linter};
use biome_l4g_formatter::{
  IndentStyle, IndentWidth, L4gFormatOptions, L4gIgnoreComments, LineEnding, LineWidth, TrailingNewline,
};
use dprint_core::configuration::{
  ConfigKeyMap, ConfigKeyValue, ConfigurationDiagnostic, GlobalConfiguration, NewLineKind,
  RECOMMENDED_GLOBAL_CONFIGURATION, ResolveConfigurationResult, get_nullable_value, get_unknown_property_diagnostics,
  get_value, resolve_new_line_kind,
};
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// The largest `maxBlankLines`. The option caps the blank lines kept from the source, so any larger value acts as
/// "keep every blank line"; the bound keeps the configuration (and dprint's cache key) small, like the bounds of
/// `lineWidth` and `indentWidth`.
pub const MAX_BLANK_LINES: u32 = 100;

/// The resolved configuration, every value already valid: the formatter's layout options, and the host's own keys.
#[derive(Clone, Debug, PartialEq)]
pub struct Configuration {
  /// The layout options. `line_ending` and `trailing_newline` are settled per file from `new_line_kind` and
  /// `eof_new_line` (see [`Configuration::options_for`]); their values here are not used.
  pub options: L4gFormatOptions,
  /// dprint's `newLineKind`: `auto` is the last line ending of the file, as `resolve_new_line_kind` decides it.
  pub new_line_kind: NewLineKind,
  pub eof_new_line: EofNewLineKind,
  /// Whether a file with parse errors is formatted (the tree it has, bogus nodes as written) or reported.
  pub format_with_errors: bool,
  /// The lint settings (the `linter` key). They do not change the formatted text, so they are not serialised.
  pub linter: LinterSettings,
}

impl Configuration {
  /// The formatter options for `text`: the line ending and the trailing newline settled against it.
  pub fn options_for(&self, text: &str) -> L4gFormatOptions {
    let mut options = self.options.clone();
    options.line_ending = match resolve_new_line_kind(text, self.new_line_kind) {
      "\r\n" => LineEnding::Crlf,
      _ => LineEnding::Lf,
    };
    options.trailing_newline = self.eof_new_line.resolve(text);
    options
  }
}

/// What to do about the end of the file (`eofNewLine`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum EofNewLineKind {
  /// End the file with a line ending.
  #[default]
  Always,
  /// End it with one only when the input already does (an empty input counts as ending with one).
  Maintain,
  /// Never end it with one.
  Never,
}

impl EofNewLineKind {
  /// The configuration names, in declaration order.
  pub const NAMES: [&'static str; 3] = ["always", "maintain", "never"];

  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Always => "always",
      Self::Maintain => "maintain",
      Self::Never => "never",
    }
  }

  /// The trailing newline to write for `text`, which `Maintain` reads.
  pub fn resolve(self, text: &str) -> TrailingNewline {
    TrailingNewline::from(match self {
      Self::Always => true,
      Self::Never => false,
      Self::Maintain => text.is_empty() || text.ends_with(['\n', '\r']),
    })
  }
}

impl fmt::Display for EofNewLineKind {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(self.as_str())
  }
}

impl FromStr for EofNewLineKind {
  type Err = String;

  fn from_str(text: &str) -> Result<Self, String> {
    match text {
      "always" => Ok(Self::Always),
      "maintain" => Ok(Self::Maintain),
      "never" => Ok(Self::Never),
      _ => Err(format!("expected one of {}", Self::NAMES.join(", "))),
    }
  }
}

impl Default for Configuration {
  /// What dprint gives when the user sets no key at all.
  fn default() -> Self {
    resolve_config(ConfigKeyMap::new(), &GlobalConfiguration::default()).config
  }
}

/// dprint needs the configuration to be serialisable because it is part of the incremental cache key, so every
/// value that changes the output is written, under the schema's key names. The formatter crate has no serde
/// dependency, so the option types are written through `as_str`.
impl Serialize for Configuration {
  fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Keys<'a> {
      line_width: u16,
      use_tabs: bool,
      indent_width: u8,
      new_line_kind: &'a str,
      keyword_case: &'a str,
      function_case: &'a str,
      identifier_case: &'a str,
      class_case: &'a str,
      align_declarations: bool,
      split_declarations: bool,
      eof_new_line: &'a str,
      ignore_node_comment_text: &'a str,
      ignore_start_comment_text: &'a str,
      ignore_end_comment_text: &'a str,
      max_blank_lines: usize,
      format_with_errors: bool,
    }
    let options = &self.options;
    let [
      ignore_node_comment_text,
      ignore_start_comment_text,
      ignore_end_comment_text,
    ] = options.ignore_comments.dprint_words().unwrap_or_default();
    Keys {
      line_width: options.line_width.value(),
      use_tabs: options.indent_style == IndentStyle::Tab,
      indent_width: options.indent_width.value(),
      new_line_kind: match self.new_line_kind {
        NewLineKind::Auto => "auto",
        NewLineKind::LineFeed => "lf",
        NewLineKind::CarriageReturnLineFeed => "crlf",
      },
      keyword_case: options.keyword_case.as_str(),
      function_case: options.function_case.as_str(),
      identifier_case: options.identifier_case.as_str(),
      class_case: options.class_case.as_str(),
      align_declarations: options.align_declarations,
      split_declarations: options.split_declarations,
      eof_new_line: self.eof_new_line.as_str(),
      ignore_node_comment_text,
      ignore_start_comment_text,
      ignore_end_comment_text,
      max_blank_lines: options.max_blank_lines,
      format_with_errors: self.format_with_errors,
    }
    .serialize(serializer)
  }
}

/// The error of a number key outside its range.
fn out_of_range(key: &str, value: u32, min: u32, max: u32) -> ConfigurationDiagnostic {
  ConfigurationDiagnostic {
    property_name: key.to_string(),
    message: format!("{key} is {value}, expected a number from {min} to {max}"),
  }
}

/// Reads the three ignore comment words, which the formatter's matcher compares with the first word of a comment.
///
/// A word the matcher cannot read (empty, or holding a character other than a letter, a digit, `_` and `-`) is
/// reported and the default stays. The three words must then differ, because the matcher would read two equal words
/// as the first of them: a word that equals another is reported against the key the user set (the later one when
/// the user set both) and goes back to its default. A default can equal a word the user set, so this repeats until
/// the three differ, which the defaults always do.
fn get_ignore_comments(config: &mut ConfigKeyMap, diagnostics: &mut Vec<ConfigurationDiagnostic>) -> L4gIgnoreComments {
  const KEYS: [&str; 3] = [
    "ignoreNodeCommentText",
    "ignoreStartCommentText",
    "ignoreEndCommentText",
  ];
  const PAIRS: [(usize, usize); 3] = [(0, 1), (0, 2), (1, 2)];
  let defaults = L4gIgnoreComments::dprint()
    .dprint_words()
    .unwrap_or_default()
    .map(str::to_string);
  let mut words = defaults.clone();
  let mut set_by_user = [false; 3];
  for (index, key) in KEYS.into_iter().enumerate() {
    let Some(word) = get_nullable_value::<String>(config, key, diagnostics) else {
      continue;
    };
    if word.is_empty() || !word.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
      diagnostics.push(ConfigurationDiagnostic {
        property_name: key.to_string(),
        message: "expected one word of letters, digits, '_' and '-', such as 'dprint-ignore'".to_string(),
      });
    } else {
      words[index] = word;
      set_by_user[index] = true;
    }
  }
  while let Some(&(first, second)) = PAIRS.iter().find(|&&(a, b)| words[a] == words[b]) {
    let culprit = if set_by_user[second] { second } else { first };
    diagnostics.push(ConfigurationDiagnostic {
      property_name: KEYS[culprit].to_string(),
      message: "expected a word that differs from the other ignore words".to_string(),
    });
    words[culprit].clone_from(&defaults[culprit]);
    set_by_user[culprit] = false;
  }
  let [node, start, end] = words;
  L4gIgnoreComments::dprint_with(node, start, end)
}

/// Reads the plugin section and the global keys.
///
/// A bad value gives a diagnostic naming the key and the formatter's default stays; an unknown key gives
/// dprint's "unknown property" diagnostic. Out-of-range numbers are replaced by the default, not clamped.
pub fn resolve_config(
  mut config: ConfigKeyMap,
  global: &GlobalConfiguration,
) -> ResolveConfigurationResult<Configuration> {
  let mut diagnostics = Vec::new();
  let d = &mut diagnostics;
  let mut options = L4gFormatOptions::default();
  let recommended = RECOMMENDED_GLOBAL_CONFIGURATION;
  let line_width = get_value(
    &mut config,
    "lineWidth",
    global.line_width.unwrap_or(recommended.line_width),
    d,
  );
  match u16::try_from(line_width)
    .ok()
    .and_then(|width| LineWidth::try_from(width).ok())
  {
    Some(width) => options.line_width = width,
    None => d.push(out_of_range(
      "lineWidth",
      line_width,
      LineWidth::MIN.into(),
      LineWidth::MAX.into(),
    )),
  }
  let indent_width = get_value(
    &mut config,
    "indentWidth",
    u32::from(global.indent_width.unwrap_or(recommended.indent_width)),
    d,
  );
  match u8::try_from(indent_width)
    .ok()
    .and_then(|width| IndentWidth::try_from(width).ok())
  {
    Some(width) => options.indent_width = width,
    None => d.push(out_of_range(
      "indentWidth",
      indent_width,
      IndentWidth::MIN.into(),
      IndentWidth::MAX.into(),
    )),
  }
  let use_tabs = get_value(
    &mut config,
    "useTabs",
    global.use_tabs.unwrap_or(recommended.use_tabs),
    d,
  );
  options.indent_style = if use_tabs { IndentStyle::Tab } else { IndentStyle::Space };
  let new_line_kind = get_value(
    &mut config,
    "newLineKind",
    global.new_line_kind.unwrap_or(recommended.new_line_kind),
    d,
  );
  options.keyword_case = get_value(&mut config, "keywordCase", options.keyword_case, d);
  options.function_case = get_value(&mut config, "functionCase", options.function_case, d);
  options.identifier_case = get_value(&mut config, "identifierCase", options.identifier_case, d);
  options.class_case = get_value(&mut config, "classCase", options.class_case, d);
  options.align_declarations = get_value(&mut config, "alignDeclarations", options.align_declarations, d);
  options.split_declarations = get_value(&mut config, "splitDeclarations", options.split_declarations, d);
  let eof_new_line = get_value(&mut config, "eofNewLine", EofNewLineKind::default(), d);
  options.ignore_comments = get_ignore_comments(&mut config, d);
  let default_blank_lines = u32::try_from(options.max_blank_lines).unwrap_or(MAX_BLANK_LINES);
  let max_blank_lines = get_value(&mut config, "maxBlankLines", default_blank_lines, d);
  if max_blank_lines <= MAX_BLANK_LINES {
    options.max_blank_lines = max_blank_lines as usize;
  } else {
    d.push(out_of_range("maxBlankLines", max_blank_lines, 0, MAX_BLANK_LINES));
  }
  let format_with_errors = get_value(&mut config, "formatWithErrors", false, d);
  let linter = match config.shift_remove(LINTER_KEY) {
    None => LinterSettings::default(),
    Some(value @ ConfigKeyValue::Object(_)) => parse_linter(&value).0,
    Some(_) => {
      d.push(ConfigurationDiagnostic {
        property_name: LINTER_KEY.to_string(),
        message: "expected an object of lint settings, such as {\"rules\": {\"style\": \"off\"}}".to_string(),
      });
      LinterSettings::default()
    }
  };
  diagnostics.extend(get_unknown_property_diagnostics(config));
  ResolveConfigurationResult {
    config: Configuration {
      options,
      new_line_kind,
      eof_new_line,
      format_with_errors,
      linter,
    },
    diagnostics,
  }
}

#[cfg(test)]
mod tests {
  use super::{Configuration, EofNewLineKind, MAX_BLANK_LINES, resolve_config};
  use biome_l4g_formatter::{IndentStyle, KeywordCase, L4gFormatOptions, L4gIgnoreComments, LineEnding};
  use dprint_core::configuration::{
    ConfigKeyMap, ConfigKeyValue, GlobalConfiguration, NewLineKind, RECOMMENDED_GLOBAL_CONFIGURATION,
  };

  fn map(entries: Vec<(&str, ConfigKeyValue)>) -> ConfigKeyMap {
    entries
      .into_iter()
      .map(|(key, value)| (key.to_string(), value))
      .collect()
  }

  fn resolve(entries: Vec<(&str, ConfigKeyValue)>) -> (Configuration, Vec<String>) {
    let resolved = resolve_config(map(entries), &GlobalConfiguration::default());
    let messages = resolved.diagnostics.iter().map(|d| d.property_name.clone()).collect();
    (resolved.config, messages)
  }

  #[test]
  fn no_keys_give_the_formatter_defaults_with_dprints_ignore_words() {
    let (config, diagnostics) = resolve(vec![]);
    assert!(diagnostics.is_empty());
    let expected = L4gFormatOptions {
      ignore_comments: L4gIgnoreComments::dprint(),
      ..L4gFormatOptions::default()
    };
    assert_eq!(config.options, expected);
    assert_eq!(config.new_line_kind, NewLineKind::LineFeed);
    assert_eq!(config.eof_new_line, EofNewLineKind::Always);
    assert!(!config.format_with_errors);
  }

  #[test]
  fn the_formatter_defaults_are_dprints_recommended_values() {
    let recommended = RECOMMENDED_GLOBAL_CONFIGURATION;
    let defaults = L4gFormatOptions::default();
    assert_eq!(u32::from(defaults.line_width.value()), recommended.line_width);
    assert_eq!(defaults.indent_width.value(), recommended.indent_width);
    assert_eq!(defaults.indent_style == IndentStyle::Tab, recommended.use_tabs);
    assert_eq!(recommended.new_line_kind, NewLineKind::LineFeed);
    assert_eq!(defaults.line_ending, LineEnding::Lf);
  }

  /// `auto` is dprint's: the last line ending of the file, and never a lone `\r`.
  #[test]
  fn auto_takes_the_last_line_ending_as_dprint_does() {
    let (config, _) = resolve(vec![("newLineKind", ConfigKeyValue::from_str("auto"))]);
    let ending = |text: &str| config.options_for(text).line_ending;
    assert_eq!(ending("a\r\nb\n"), LineEnding::Lf);
    assert_eq!(ending("a\nb\r\n"), LineEnding::Crlf);
    assert_eq!(ending("a\rb"), LineEnding::Lf);
    assert_eq!(ending("a"), LineEnding::Lf);
    let (config, _) = resolve(vec![("newLineKind", ConfigKeyValue::from_str("crlf"))]);
    assert_eq!(config.options_for("a\n").line_ending, LineEnding::Crlf);
  }

  #[test]
  fn maintain_follows_the_text() {
    for (text, kept) in [
      ("", true),
      ("A = 1\n", true),
      ("A = 1\r", true),
      ("A = 1", false),
      ("A = 'é'", false),
    ] {
      assert_eq!(EofNewLineKind::Maintain.resolve(text).value(), kept, "{text:?}");
    }
    assert!(EofNewLineKind::Always.resolve("A = 1").value());
    assert!(!EofNewLineKind::Never.resolve("A = 1\n").value());
  }

  #[test]
  fn new_line_kind_takes_dprints_values_only() {
    for (name, expected) in [
      ("auto", NewLineKind::Auto),
      ("lf", NewLineKind::LineFeed),
      ("crlf", NewLineKind::CarriageReturnLineFeed),
    ] {
      let (config, diagnostics) = resolve(vec![("newLineKind", ConfigKeyValue::from_str(name))]);
      assert!(diagnostics.is_empty(), "{name}");
      assert_eq!(config.new_line_kind, expected);
    }
    let (config, diagnostics) = resolve(vec![("newLineKind", ConfigKeyValue::from_str("cr"))]);
    assert_eq!(diagnostics, ["newLineKind"]);
    assert_eq!(config.new_line_kind, NewLineKind::LineFeed);
  }

  #[test]
  fn global_keys_count_only_when_set() {
    let global = GlobalConfiguration {
      line_width: Some(80),
      use_tabs: Some(true),
      indent_width: Some(4),
      new_line_kind: Some(NewLineKind::CarriageReturnLineFeed),
    };
    let options = resolve_config(ConfigKeyMap::new(), &global).config.options;
    assert_eq!(options.line_width.value(), 80);
    assert_eq!(options.indent_style, IndentStyle::Tab);
    assert_eq!(options.indent_width.value(), 4);
    assert_eq!(
      resolve_config(ConfigKeyMap::new(), &global).config.new_line_kind,
      NewLineKind::CarriageReturnLineFeed
    );
  }

  #[test]
  fn a_plugin_key_wins_over_a_global_key() {
    let global = GlobalConfiguration {
      line_width: Some(80),
      ..GlobalConfiguration::default()
    };
    let resolved = resolve_config(map(vec![("lineWidth", ConfigKeyValue::from_i32(100))]), &global);
    assert!(resolved.diagnostics.is_empty());
    assert_eq!(resolved.config.options.line_width.value(), 100);
  }

  #[test]
  fn plugin_keys_read_into_the_formatter_options() {
    let (config, diagnostics) = resolve(vec![
      ("keywordCase", ConfigKeyValue::from_str("upper")),
      ("alignDeclarations", ConfigKeyValue::from_bool(false)),
      ("splitDeclarations", ConfigKeyValue::from_bool(true)),
      ("eofNewLine", ConfigKeyValue::from_str("never")),
      ("maxBlankLines", ConfigKeyValue::from_i32(0)),
      ("formatWithErrors", ConfigKeyValue::from_bool(true)),
    ]);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    assert_eq!(config.options.keyword_case, KeywordCase::Upper);
    assert!(!config.options.align_declarations);
    assert!(config.options.split_declarations);
    assert_eq!(config.options.max_blank_lines, 0);
    assert!(config.format_with_errors);
    assert_eq!(config.eof_new_line, EofNewLineKind::Never);
  }

  #[test]
  fn an_unknown_key_is_a_diagnostic() {
    let (_, diagnostics) = resolve(vec![("keywordcase", ConfigKeyValue::from_str("upper"))]);
    assert_eq!(diagnostics, ["keywordcase"]);
  }

  #[test]
  fn an_invalid_value_is_a_diagnostic_and_keeps_the_default() {
    let (config, mut names) = resolve(vec![
      ("keywordCase", ConfigKeyValue::from_str("shout")),
      ("lineWidth", ConfigKeyValue::from_i32(0)),
      ("indentWidth", ConfigKeyValue::from_i32(25)),
      ("maxBlankLines", ConfigKeyValue::from_str("many")),
      ("newLineKind", ConfigKeyValue::from_str("system")),
    ]);
    names.sort_unstable();
    assert_eq!(
      names,
      [
        "indentWidth",
        "keywordCase",
        "lineWidth",
        "maxBlankLines",
        "newLineKind"
      ]
    );
    assert_eq!(config, Configuration::default());
  }

  #[test]
  fn numbers_outside_the_range_name_the_range() {
    let resolved = resolve_config(
      map(vec![("lineWidth", ConfigKeyValue::from_i32(321))]),
      &GlobalConfiguration::default(),
    );
    assert_eq!(
      resolved.diagnostics[0].message,
      "lineWidth is 321, expected a number from 1 to 320"
    );
    assert_eq!(resolved.config.options.line_width.value(), 120);
  }

  #[test]
  fn a_bad_global_value_is_a_diagnostic_and_keeps_the_default() {
    let global = GlobalConfiguration {
      line_width: Some(500),
      indent_width: Some(30),
      ..GlobalConfiguration::default()
    };
    let resolved = resolve_config(ConfigKeyMap::new(), &global);
    let messages: Vec<_> = resolved.diagnostics.iter().map(|d| d.message.as_str()).collect();
    assert_eq!(
      messages,
      [
        "lineWidth is 500, expected a number from 1 to 320",
        "indentWidth is 30, expected a number from 0 to 24"
      ]
    );
    assert_eq!(resolved.config.options.line_width.value(), 120);
    assert_eq!(resolved.config.options.indent_width.value(), 2);
  }

  /// A number that does not fit the type the formatter uses is out of range, not a wrap-around.
  #[test]
  fn a_number_past_the_integer_type_is_out_of_range() {
    let (config, diagnostics) = resolve(vec![
      ("lineWidth", ConfigKeyValue::from_i32(65_656)),
      ("indentWidth", ConfigKeyValue::from_i32(256)),
    ]);
    assert_eq!(diagnostics, ["lineWidth", "indentWidth"]);
    assert_eq!(config.options, Configuration::default().options);
  }

  #[test]
  fn the_range_edges_are_accepted() {
    for (key, value) in [
      ("lineWidth", 1),
      ("lineWidth", 320),
      ("indentWidth", 0),
      ("indentWidth", 24),
    ] {
      let (_, diagnostics) = resolve(vec![(key, ConfigKeyValue::from_i32(value))]);
      assert!(diagnostics.is_empty(), "{key} {value}");
    }
  }

  #[test]
  fn eof_new_line_reads_each_of_its_names() {
    for kind in [EofNewLineKind::Always, EofNewLineKind::Maintain, EofNewLineKind::Never] {
      let (config, diagnostics) = resolve(vec![("eofNewLine", ConfigKeyValue::from_str(kind.as_str()))]);
      assert!(diagnostics.is_empty(), "{kind}");
      assert_eq!(config.eof_new_line, kind);
    }
  }

  #[test]
  fn ignore_words_are_configurable() {
    let (config, diagnostics) = resolve(vec![("ignoreNodeCommentText", ConfigKeyValue::from_str("keep-as-is"))]);
    assert!(diagnostics.is_empty());
    assert_eq!(
      config.options.ignore_comments.dprint_words(),
      Some(["keep-as-is", "dprint-ignore-start", "dprint-ignore-end"])
    );
  }

  /// The matcher reads the first word of a comment (letters, digits, `_` and `-`), so any other text never matches.
  #[test]
  fn an_ignore_word_the_matcher_cannot_read_is_a_diagnostic_and_keeps_the_default() {
    for bad in ["", "dprint:ignore", "dprint.ignore", "two words"] {
      let (config, diagnostics) = resolve(vec![("ignoreEndCommentText", ConfigKeyValue::from_str(bad))]);
      assert_eq!(diagnostics, ["ignoreEndCommentText"], "{bad:?}");
      assert_eq!(config.options.ignore_comments, L4gIgnoreComments::dprint(), "{bad:?}");
    }
  }

  #[test]
  fn two_ignore_words_that_are_equal_are_a_diagnostic() {
    let (config, diagnostics) = resolve(vec![
      ("ignoreNodeCommentText", ConfigKeyValue::from_str("same")),
      ("ignoreStartCommentText", ConfigKeyValue::from_str("same")),
    ]);
    assert_eq!(diagnostics, ["ignoreStartCommentText"]);
    assert_eq!(
      config.options.ignore_comments.dprint_words(),
      Some(["same", "dprint-ignore-start", "dprint-ignore-end"])
    );
  }

  /// A word the user set that equals another key's default is reported against the key the user set, and the
  /// key the user did not set is left alone.
  #[test]
  fn an_ignore_word_equal_to_another_keys_default_is_reported_against_the_key_the_user_set() {
    let (config, diagnostics) = resolve(vec![(
      "ignoreNodeCommentText",
      ConfigKeyValue::from_str("dprint-ignore-end"),
    )]);
    assert_eq!(diagnostics, ["ignoreNodeCommentText"]);
    assert_eq!(config.options.ignore_comments, L4gIgnoreComments::dprint());
    let (config, diagnostics) = resolve(vec![(
      "ignoreEndCommentText",
      ConfigKeyValue::from_str("dprint-ignore"),
    )]);
    assert_eq!(diagnostics, ["ignoreEndCommentText"]);
    assert_eq!(config.options.ignore_comments, L4gIgnoreComments::dprint());
  }

  /// Putting a key back to its default can collide with a word the user set; the final three are always distinct.
  #[test]
  fn reverting_an_ignore_word_to_its_default_never_leaves_two_words_equal() {
    let (config, diagnostics) = resolve(vec![
      ("ignoreNodeCommentText", ConfigKeyValue::from_str("dprint-ignore-start")),
      ("ignoreStartCommentText", ConfigKeyValue::from_str("dprint-ignore-end")),
    ]);
    assert_eq!(diagnostics, ["ignoreStartCommentText", "ignoreNodeCommentText"]);
    assert_eq!(config.options.ignore_comments, L4gIgnoreComments::dprint());
  }

  #[test]
  fn max_blank_lines_is_bounded_and_rejects_negatives() {
    for value in [0, 1, 2, MAX_BLANK_LINES] {
      let (config, diagnostics) = resolve(vec![("maxBlankLines", ConfigKeyValue::from_i32(value as i32))]);
      assert!(diagnostics.is_empty(), "{value}");
      assert_eq!(config.options.max_blank_lines, value as usize);
    }
    for value in [-1, MAX_BLANK_LINES as i32 + 1, i32::MAX] {
      let (config, diagnostics) = resolve(vec![("maxBlankLines", ConfigKeyValue::from_i32(value))]);
      assert_eq!(diagnostics, ["maxBlankLines"], "{value}");
      assert_eq!(config.options.max_blank_lines, 1);
    }
  }
}
