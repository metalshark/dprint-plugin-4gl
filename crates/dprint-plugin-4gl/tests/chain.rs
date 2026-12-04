//! A chain of binary operators over the parser's limit is an error value with its position, never a crash, and a chain
//! at the limit formats. The formatter crate tests the stack; this tests the message dprint shows.

use dprint_plugin_4gl::{Configuration, FormatFailure, format_text};

fn format(text: &str, config: &Configuration) -> Result<Option<String>, FormatFailure> {
  format_text(text, config, &|| false)
}

const LIMIT: usize = 200;
const CHAIN_MESSAGE: &str = "An operator chain is longer than 200 operators.";

fn chain(operators: usize) -> String {
  format!("X = 1{}\n", " + 1".repeat(operators))
}

#[test]
fn a_chain_at_the_limit_formats() {
  let formatted = format(&chain(LIMIT), &Configuration::default()).expect("a chain at the limit formats");
  let formatted = formatted.expect("the long line is wrapped");
  assert_eq!(formatted.matches(" + 1").count(), LIMIT);
}

#[test]
fn a_chain_over_the_limit_is_an_error_value_with_its_position() {
  let error = format(&chain(LIMIT + 1), &Configuration::default()).unwrap_err();
  let FormatFailure::ParseErrors { count: 1, reported } = &error else {
    panic!("expected one parse error, got {error}");
  };
  assert!(reported[0].starts_with("1:"), "{error}");
  assert!(reported[0].ends_with(CHAIN_MESSAGE), "{error}");
}

#[test]
fn a_very_long_chain_is_an_error_value_not_a_crash() {
  let error = format(&chain(100_000), &Configuration::default()).unwrap_err();
  let FormatFailure::ParseErrors { reported, .. } = &error else {
    panic!("expected parse errors, got {error}");
  };
  assert!(reported.iter().any(|line| line.ends_with(CHAIN_MESSAGE)), "{error}");
}

#[test]
fn a_chain_over_the_limit_is_kept_as_written_with_format_with_errors() {
  let config = Configuration {
    format_with_errors: true,
    ..Configuration::default()
  };
  let text = chain(LIMIT + 1);
  let formatted = format(&text, &config).expect("format with errors does not fail");
  assert_eq!(formatted.unwrap_or_else(|| text.clone()), text);
}
