//! The spec harness: parses one fixture, checks the parse invariants and the expected outcome, and snapshots the input,
//! the syntax tree (CST) and the diagnostics, as Biome's GraphQL parser tests do.
//!
//! The typed tree (AST) is derived from the CST, so it is not stored. The outcome check still reads it in memory: an
//! `ok` fixture must have no `missing (required)` slot.

use crate::invariants;
use std::path::{Path, PathBuf};

/// A path under the crate root, resolved when the test runs. The spec macro embeds paths relative to the crate root,
/// so a renamed checkout does not leave absolute paths to a deleted folder in a binary that was not rebuilt.
fn crate_path(relative: impl AsRef<Path>) -> PathBuf {
    let root = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR is set when running cargo tests");
    Path::new(&root).join(relative)
}

use biome_console::fmt::{Formatter, Termcolor};
use biome_console::markup;
use biome_diagnostics::DiagnosticExt;
use biome_diagnostics::display::PrintDiagnostic;
use biome_diagnostics::termcolor;
use biome_rowan::SyntaxKind;
use std::fmt::Write;
use std::fs;

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ExpectedOutcome {
    Pass,
    Fail,
}

pub fn run(test_case: &str, _snapshot_name: &str, test_directory: &str, outcome_str: &str) {
    let outcome = match outcome_str {
        "ok" => ExpectedOutcome::Pass,
        "error" => ExpectedOutcome::Fail,
        _ => panic!("Invalid expected outcome {outcome_str}"),
    };

    let test_case_path = crate_path(test_case);
    let test_directory = crate_path(test_directory);

    let file_name = test_case_path
        .file_name()
        .expect("Expected test to have a file name")
        .to_str()
        .expect("File name to be valid UTF8");

    let content = fs::read_to_string(&test_case_path)
        .expect("Expected test path to be a readable file in UTF8 encoding");

    let parsed = invariants::check(&content, &|| test_case.to_string());

    let formatted_ast = format!("{:#?}", parsed.tree());

    let mut snapshot = String::new();
    writeln!(snapshot, "## Input\n```src\n{content}\n```\n").unwrap();
    writeln!(
        snapshot,
        r#"## CST

```
{:#?}
```
"#,
        parsed.syntax()
    )
    .unwrap();

    // The diagnostics are in source order (checked by the invariants).
    let diagnostics = parsed.diagnostics();
    if !diagnostics.is_empty() {
        let mut diagnostics_buffer = termcolor::Buffer::no_color();

        let termcolor = &mut Termcolor(&mut diagnostics_buffer);
        let mut formatter = Formatter::new(termcolor);

        for diagnostic in diagnostics {
            let error = diagnostic
                .clone()
                .with_file_path(file_name)
                .with_file_source_code(&content);

            formatter
                .write_markup(markup! { { PrintDiagnostic::verbose(&error) } })
                .expect("failed to emit diagnostic");
        }

        let formatted_diagnostics =
            std::str::from_utf8(diagnostics_buffer.as_slice()).expect("non utf8 in error buffer");

        if outcome != ExpectedOutcome::Fail {
            panic!(
                "Expected no errors to be present in a test case that is expected to pass but the following diagnostics are present:\n{formatted_diagnostics}"
            )
        }

        writeln!(snapshot, "## Diagnostics\n\n```").unwrap();
        snapshot.write_str(formatted_diagnostics).unwrap();

        writeln!(snapshot, "```\n").unwrap();
    }

    match outcome {
        ExpectedOutcome::Pass => {
            let missing_required = formatted_ast.contains("missing (required)");
            if missing_required
                || parsed
                    .syntax()
                    .descendants()
                    .any(|node| node.kind().is_bogus())
            {
                panic!(
                    "Parsed tree of a 'OK' test case should not contain any missing required children or bogus nodes:\n{}",
                    if formatted_ast.len() > 6000 {
                        &formatted_ast[..6000]
                    } else {
                        &formatted_ast
                    }
                );
            }
        }
        ExpectedOutcome::Fail => {
            if parsed.diagnostics().is_empty() {
                panic!("Failing test must have diagnostics");
            }
        }
    }

    insta::with_settings!({
        prepend_module_to_snapshot => false,
        snapshot_path => &test_directory,
    }, {
        insta::assert_snapshot!(file_name, snapshot);
    });
}
