//! Hostile input reaches `format_text` as an error value or a bounded output, never a panic or an output that grows
//! faster than the input. Each case is small enough for a debug test run.

use dprint_plugin_4gl::{Configuration, FormatFailure, format_text};

fn format(text: &str, config: &Configuration) -> Result<Option<String>, FormatFailure> {
  format_text(text, config, &|| false)
}

fn with_errors() -> Configuration {
  Configuration {
    format_with_errors: true,
    ..Configuration::default()
  }
}

/// Past the nesting limit a `Trbegin` is a bare statement; with `formatWithErrors` a long run of them must not indent
/// each line one level further than the last (which grows the output with the square of the run).
#[test]
fn a_run_of_trbegin_past_the_nesting_limit_has_a_bounded_indent() {
  let lines = 3_000;
  let text = "Trbegin [F:X]\n".repeat(lines);
  let output = format(&text, &with_errors()).expect("formats").unwrap_or(text);
  let widest = output.lines().map(str::len).max().unwrap_or(0);
  // 200 levels of 2 columns, and the statement.
  assert!(
    widest <= 200 * 2 + "Trbegin [F:X]".len(),
    "a line is {widest} columns wide"
  );
  assert_eq!(output.lines().count(), lines);
}

/// One diagnostic per line: every one is counted, ten are shown.
#[test]
fn a_file_of_junk_is_counted_and_capped_in_the_message() {
  let text = "Endif\n".repeat(20_000);
  let Err(FormatFailure::ParseErrors { count, reported }) = format(&text, &Configuration::default()) else {
    panic!("expected parse errors");
  };
  assert_eq!(count, 20_000);
  assert_eq!(reported.len(), 10);
}

#[test]
fn nul_and_control_characters_are_an_error_value_or_kept() {
  for text in ["A = 1\0\n", "\0", "A = '\u{7}'\n", "\u{feff}\u{feff}A = 1\n"] {
    match format(text, &Configuration::default()) {
      Ok(_) | Err(FormatFailure::ParseErrors { .. }) => {}
      Err(other) => panic!("{text:?}: {other}"),
    }
  }
}

#[test]
fn a_very_long_identifier_and_string_format() {
  let name = "A".repeat(200_000);
  let text = format!("{name} = '{}'\n", "x".repeat(200_000));
  let output = format(&text, &Configuration::default()).expect("formats");
  assert_eq!(output, None, "already formatted");
}

#[test]
fn mixed_and_lone_carriage_return_line_endings_format() {
  for text in ["A=1\rB=2\r\nC=3\n", "\r\r\r", "A=1\r"] {
    format(text, &Configuration::default()).expect("formats");
  }
}
