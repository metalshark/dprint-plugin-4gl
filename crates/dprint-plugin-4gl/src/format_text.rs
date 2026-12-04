//! Text in, text out: decode, parse, format, and report every failure as a [`FormatFailure`] (never a panic).
//!
//! `FormatFailure` is this crate's error value rather than `dprint_core::plugins::FormatError` (an `anyhow`-style
//! error) so tests can match on the kind of failure; the wasm handler turns it into a `FormatError` with its text.

use crate::configuration::Configuration;
use biome_diagnostics::PrintDescription;
use biome_l4g_parser::parse_l4g;
use std::fmt;

/// The most parse errors a failure message lists. The count says how many there are; the rest are left out, so the
/// message stays short for a file of junk.
const MAX_REPORTED_ERRORS: usize = 10;

/// Why a file was not formatted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatFailure {
  /// The bytes are not UTF-8; the position is that of the first invalid byte.
  InvalidUtf8 { line: usize, column: usize },
  /// The file is longer than [`MAX_FILE_BYTES`].
  TooLarge { bytes: usize },
  /// The file has parse errors and `formatWithErrors` is off: how many, and the first few as `line:column: message`.
  ParseErrors { count: usize, reported: Vec<String> },
  /// The formatter failed.
  Formatter(String),
  /// The host cancelled the request (checked between the phases: decode, parse, format).
  Cancelled,
}

impl fmt::Display for FormatFailure {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::InvalidUtf8 { line, column } => write!(
        f,
        "the file is not valid UTF-8 (first invalid byte at {line}:{column}): re-save it as UTF-8"
      ),
      Self::TooLarge { bytes } => write!(
        f,
        "the file is {bytes} bytes; the plugin formats files of up to {MAX_FILE_BYTES} bytes ({} MiB)",
        MAX_FILE_BYTES / (1024 * 1024)
      ),
      Self::ParseErrors { count, reported } => {
        let plural = if *count == 1 { "" } else { "s" };
        write!(f, "{count} parse error{plural}")?;
        if *count > reported.len() {
          write!(f, ", {} more not shown", count - reported.len())?;
        }
        for line in reported {
          write!(f, "\n  {line}")?;
        }
        Ok(())
      }
      Self::Formatter(message) => write!(f, "format error: {message}"),
      Self::Cancelled => f.write_str("the host cancelled the format request"),
    }
  }
}

impl std::error::Error for FormatFailure {}

/// The 1-based line and column of a byte offset. The column counts characters, as an editor shows it.
fn position(text: &str, offset: usize) -> (usize, usize) {
  // An offset inside a character (it should not be) is moved back to the character start.
  let mut end = offset.min(text.len());
  while !text.is_char_boundary(end) {
    end -= 1;
  }
  let head = &text[..end];
  let line = head.matches('\n').count() + 1;
  let column = head.rsplit('\n').next().map_or(0, |last| last.chars().count()) + 1;
  (line, column)
}

/// The largest file the plugin formats, in bytes: 4 MiB.
///
/// A safety bound, about 30 times the largest real script seen (122 KB). Formatting needs a few hundred bytes of
/// WebAssembly memory per byte of a dense file and the module addresses 4 GiB: a 16 MiB file of `A=1` lines runs it
/// out of memory, which is a trap with no message (dprint then stops the whole run). At 4 MiB the same file peaks
/// at about 2 GB in the dprint process. Pathological indentation (hundreds of nested blocks at a large
/// `indentWidth`) multiplies the output further; no bound short of refusing such files removes that.
pub const MAX_FILE_BYTES: usize = 4 * 1024 * 1024;

/// Decodes the bytes dprint hands the plugin as UTF-8, refusing a file over [`MAX_FILE_BYTES`].
///
/// The error gives the line and column of the first invalid byte (dprint adds the file name). The file is not
/// decoded from another encoding: the plugin formats UTF-8 only.
pub fn decode(bytes: Vec<u8>) -> Result<String, FormatFailure> {
  if bytes.len() > MAX_FILE_BYTES {
    return Err(FormatFailure::TooLarge { bytes: bytes.len() });
  }
  String::from_utf8(bytes).map_err(|error| {
    let valid_up_to = error.utf8_error().valid_up_to();
    let valid = std::str::from_utf8(&error.as_bytes()[..valid_up_to]).unwrap_or_default();
    let (line, column) = position(valid, valid_up_to);
    FormatFailure::InvalidUtf8 { line, column }
  })
}

/// Formats `text`, asking `is_cancelled` between the phases (the wasm handler passes dprint's cancellation token;
/// the parse and the format themselves are not interrupted).
///
/// Returns `Ok(None)` when the formatted text equals the input, and `Err` when the file has parse errors (unless
/// `formatWithErrors` is set), the formatter fails or the host cancelled. The failure holds the error count and the
/// first 10 diagnostics with their line and column: the parser keeps every diagnostic, and this host caps the list
/// it shows. This is the one place that decides what a parse error means for the output.
pub fn format_text(
  text: &str,
  config: &Configuration,
  is_cancelled: &dyn Fn() -> bool,
) -> Result<Option<String>, FormatFailure> {
  let cancelled = || {
    if is_cancelled() {
      Err(FormatFailure::Cancelled)
    } else {
      Ok(())
    }
  };
  cancelled()?;
  let parse = parse_l4g(text);
  cancelled()?;
  if parse.has_errors() && !config.format_with_errors {
    let diagnostics = parse.diagnostics();
    let reported = diagnostics
      .iter()
      .take(MAX_REPORTED_ERRORS)
      .map(|diagnostic| match diagnostic.span() {
        Some(span) => {
          let (line, column) = position(text, usize::from(span.start()));
          format!("{line}:{column}: {}", PrintDescription(diagnostic))
        }
        None => PrintDescription(diagnostic).to_string(),
      })
      .collect();
    return Err(FormatFailure::ParseErrors {
      count: diagnostics.len(),
      reported,
    });
  }
  let code = biome_l4g_formatter::format(config.options_for(text), &parse.syntax())
    .map_err(|error| FormatFailure::Formatter(error.to_string()))?;
  cancelled()?;
  Ok(if code == text { None } else { Some(code) })
}

#[cfg(test)]
mod tests {
  use super::{FormatFailure, MAX_FILE_BYTES, MAX_REPORTED_ERRORS, decode, position};
  use crate::configuration::{Configuration, resolve_config};
  use dprint_core::configuration::{ConfigKeyMap, ConfigKeyValue, GlobalConfiguration};
  use std::cell::Cell;

  fn format(text: &str, config: &Configuration) -> Result<Option<String>, FormatFailure> {
    super::format_text(text, config, &|| false)
  }

  /// A cancel at any phase boundary is an error value; with no cancel the same call formats.
  #[test]
  fn a_cancelled_request_is_an_error_value_at_every_phase() {
    let cancel_after = |after: usize| {
      let checks = Cell::new(0);
      super::format_text("a=1\n", &defaults(), &|| {
        checks.set(checks.get() + 1);
        checks.get() > after
      })
    };
    for after in 0..3 {
      assert_eq!(
        cancel_after(after),
        Err(FormatFailure::Cancelled),
        "cancel at check {after}"
      );
    }
    assert_eq!(cancel_after(3).unwrap().as_deref(), Some("a = 1\n"));
  }

  fn defaults() -> Configuration {
    Configuration::default()
  }

  fn with(key: &str, value: ConfigKeyValue) -> Configuration {
    let config = std::iter::once((key.to_string(), value)).collect::<ConfigKeyMap>();
    resolve_config(config, &GlobalConfiguration::default()).config
  }

  #[test]
  fn position_is_one_based() {
    assert_eq!(position("ab\ncd", 0), (1, 1));
    assert_eq!(position("ab\ncd", 4), (2, 2));
    assert_eq!(position("ab", 99), (1, 3));
  }

  #[test]
  fn position_counts_characters_not_bytes() {
    // "é" is two bytes: the column of the `b` after it is 3, not 4.
    assert_eq!(position("é b", 3), (1, 3));
    assert_eq!(position("x\néé!", 6), (2, 3));
    // An offset inside a character moves back to its start.
    assert_eq!(position("é", 1), (1, 1));
  }

  #[test]
  fn bad_utf8_gives_line_and_column() {
    let error = decode(b"A = 'caf\xe9'\n".to_vec()).unwrap_err();
    assert_eq!(error, FormatFailure::InvalidUtf8 { line: 1, column: 9 });
    assert_eq!(
      error.to_string(),
      "the file is not valid UTF-8 (first invalid byte at 1:9): re-save it as UTF-8"
    );
    // The column counts the characters before the bad byte, not bytes: "é" is one column.
    let mut bytes = "A = 1\nxé = ".as_bytes().to_vec();
    bytes.push(0xff);
    assert_eq!(
      decode(bytes).unwrap_err(),
      FormatFailure::InvalidUtf8 { line: 2, column: 6 }
    );
    assert_eq!(decode("A = 1\n".as_bytes().to_vec()).unwrap(), "A = 1\n");
  }

  #[test]
  fn a_file_over_the_limit_is_an_error_value_that_names_the_limit() {
    let error = decode(vec![b'a'; MAX_FILE_BYTES + 1]).unwrap_err();
    assert_eq!(
      error,
      FormatFailure::TooLarge {
        bytes: MAX_FILE_BYTES + 1
      }
    );
    assert_eq!(
      error.to_string(),
      format!(
        "the file is {} bytes; the plugin formats files of up to {MAX_FILE_BYTES} bytes (4 MiB)",
        MAX_FILE_BYTES + 1
      )
    );
    assert_eq!(decode(vec![b'a'; MAX_FILE_BYTES]).unwrap().len(), MAX_FILE_BYTES);
  }

  #[test]
  fn deep_nesting_is_an_error_value_not_a_crash() {
    let text = format!("A = {}1{}\n", "(".repeat(100_000), ")".repeat(100_000));
    let error = format(&text, &defaults()).unwrap_err().to_string();
    assert!(error.contains("Nesting is deeper than"), "{error}");
  }

  #[test]
  fn a_parse_error_after_non_ascii_text_reports_the_character_column() {
    let error = format("A = 'éé' )\n", &defaults()).unwrap_err().to_string();
    assert!(error.starts_with("1 parse error\n  1:10: "), "{error}");
  }

  #[test]
  fn parse_errors_are_an_error_value_with_a_position() {
    let error = format("If 1\nA = 1\n", &defaults()).unwrap_err().to_string();
    assert!(error.contains("parse error"), "{error}");
    assert!(error.contains("\n  3:1: "), "{error}");
  }

  /// The failure lists the first few errors and counts the rest, whatever the parser itself caps.
  #[test]
  fn many_parse_errors_are_counted_and_the_extra_ones_are_not_shown() {
    let text = ")\n".repeat(40);
    let FormatFailure::ParseErrors { count, reported } = format(&text, &defaults()).unwrap_err() else {
      panic!("expected parse errors");
    };
    assert!(count > MAX_REPORTED_ERRORS, "{count}");
    assert_eq!(reported.len(), MAX_REPORTED_ERRORS);
    let message = FormatFailure::ParseErrors { count, reported }.to_string();
    let dropped = count - MAX_REPORTED_ERRORS;
    assert!(
      message.starts_with(&format!("{count} parse errors, {dropped} more not shown\n  1:")),
      "{message}"
    );
    assert_eq!(message.lines().count(), 1 + MAX_REPORTED_ERRORS);
  }

  #[test]
  fn format_with_errors_formats_the_tree_it_has() {
    let config = with("formatWithErrors", ConfigKeyValue::from_bool(true));
    assert!(format("If 1\na=1\n", &config).is_ok());
  }

  #[test]
  fn new_line_kind_sets_the_line_ending() {
    let lf = defaults();
    let crlf = with("newLineKind", ConfigKeyValue::from_str("crlf"));
    let auto = with("newLineKind", ConfigKeyValue::from_str("auto"));
    assert_eq!(
      format("a=1\r\nb=2\r\n", &lf).unwrap().as_deref(),
      Some("a = 1\nb = 2\n")
    );
    assert_eq!(
      format("a=1\nb=2\n", &crlf).unwrap().as_deref(),
      Some("a = 1\r\nb = 2\r\n")
    );
    assert_eq!(
      format("a=1\r\nb=2\r\n", &auto).unwrap().as_deref(),
      Some("a = 1\r\nb = 2\r\n")
    );
    // `auto` is the last line ending of the file, as in dprint's own plugins.
    assert_eq!(
      format("a=1\nb=2\r\n", &auto).unwrap().as_deref(),
      Some("a = 1\r\nb = 2\r\n")
    );
    assert_eq!(
      format("a=1\r\nb=2\n", &auto).unwrap().as_deref(),
      Some("a = 1\nb = 2\n")
    );
  }

  #[test]
  fn formatted_input_is_no_change() {
    assert_eq!(format("A = 1\n", &defaults()).unwrap(), None);
    assert_eq!(format("", &defaults()).unwrap(), None);
  }

  #[test]
  fn unformatted_input_is_rewritten() {
    // The default identifier case keeps the source case, so only the spacing changes.
    assert_eq!(format("a=1\n", &defaults()).unwrap().as_deref(), Some("a = 1\n"));
  }
}
