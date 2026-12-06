//! The spec harness: runs one rule on one fixture and snapshots the input and the rendered diagnostics, in the format of
//! Biome's analyzer spec tests.
//!
//! The group and the rule come from the folder, `tests/<specs|suppression>/<group>/<rule>/`. A fixture must parse
//! cleanly. `<fixture>.options.json`, next to it, holds the options of the rule as a JSON object. A fixture whose
//! name contains `valid` (and not `invalid`) must say `should not generate diagnostics` in a comment; a comment saying
//! `should generate diagnostics` is checked too. In the suppression tests, the suppression actions are shown under each
//! diagnostic, and each one must leave a script that parses.

use biome_analyze::options::RuleOptions;
use biome_analyze::{
    ActionFilter, AnalysisFilter, AnalyzerAction, AnalyzerConfiguration, AnalyzerOptions,
    AnalyzerRules, ControlFlow, Never, RuleFilter, RuleKey,
};
use biome_console::fmt::{Formatter, Termcolor};
use biome_console::markup;
use biome_diagnostics::advice::CodeSuggestionAdvice;
use biome_diagnostics::termcolor::NoColor;
use biome_diagnostics::{DiagnosticExt, Error, PrintDiagnostic};
use biome_l4g_analyze::options::*;
use biome_l4g_parser::parse_l4g;
use biome_l4g_syntax::{L4gLanguage, L4gRoot};
use biome_rowan::{AstNode, Direction};
use serde::de::DeserializeOwned;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::slice;

/// A path under the crate root. The spec macro embeds paths relative to the crate root.
fn crate_path(relative: &str) -> PathBuf {
    let root = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR is set when running cargo tests");
    Path::new(&root).join(relative)
}

pub fn run(test_case: &str, _: &str, _: &str, kind: &str) {
    let suppression = match kind {
        "lint" => false,
        "suppression" => true,
        _ => panic!("unknown test kind {kind}"),
    };
    let path = crate_path(test_case);
    let file_name = path.file_name().unwrap().to_str().unwrap();
    let mut folders = path
        .parent()
        .unwrap()
        .iter()
        .rev()
        .map(|c| c.to_str().unwrap());
    let rule = folders.next().unwrap();
    let group = folders.next().unwrap();
    let rule_key = biome_l4g_analyze::METADATA
        .find_rule(group, rule)
        .unwrap_or_else(|| {
            panic!(
                "{test_case}: no rule {group}/{rule}; a fixture lives in <specs|suppression>/<group>/<rule>/"
            )
        });

    let source = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{test_case}: {e}"));
    let parse = parse_l4g(&source);
    assert!(
        parse.diagnostics().is_empty(),
        "{test_case}: the fixture does not parse: {:?}",
        parse.diagnostics()
    );
    let root = parse.tree();

    let options = analyzer_options(&path, rule_key);
    let rule_filter = RuleFilter::Rule(group, rule);
    let filter = AnalysisFilter {
        enabled_rules: Some(slice::from_ref(&rule_filter)),
        ..AnalysisFilter::default()
    };
    let count = |root: &L4gRoot| {
        let mut count = 0;
        biome_l4g_analyze::analyze(root, filter, &options, |signal| {
            // The rule's diagnostics, and an unused suppression; not the warning about the `<explanation>` placeholder.
            count += usize::from(signal.diagnostic().is_some_and(|d| {
                biome_diagnostics::Diagnostic::category(&d)
                    .is_some_and(|c| c.name() != "suppressions/incorrect")
            }));
            ControlFlow::<Never>::Continue(())
        });
        count
    };
    let before = count(&root);
    let mut diagnostics = Vec::new();
    biome_l4g_analyze::analyze(&root, filter, &options, |signal| {
        if let Some(mut diagnostic) = signal.diagnostic() {
            for action in signal.actions(ActionFilter::all()) {
                if action.is_suppression() == suppression {
                    let output = check_action(test_case, &source, &action);
                    // A suppression must silence its diagnostic, and not be reported as unused.
                    if suppression {
                        assert!(
                            count(&parse_l4g(&output).tree()) < before,
                            "{test_case}: the suppression does not silence the diagnostic:\n{output}"
                        );
                    }
                    diagnostic = diagnostic.add_code_suggestion(CodeSuggestionAdvice::from(action));
                }
            }
            diagnostics.push(render(file_name, &source, diagnostic.into()));
        }
        ControlFlow::<Never>::Continue(())
    });

    check_expectation_comment(test_case, file_name, &root, &diagnostics);

    let mut snapshot = String::new();
    writeln!(snapshot, "# Input\n```src\n{source}\n```\n").unwrap();
    if !diagnostics.is_empty() {
        writeln!(snapshot, "# Diagnostics").unwrap();
        for diagnostic in &diagnostics {
            writeln!(snapshot, "```\n{diagnostic}\n```\n").unwrap();
        }
    }

    insta::with_settings!({
        prepend_module_to_snapshot => false,
        snapshot_path => path.parent().unwrap(),
    }, {
        insta::assert_snapshot!(file_name, snapshot, file_name);
    });
}

/// The options of the analyzer: the file path, which some rules read, and the options of the rule when the fixture
/// has an options file.
fn analyzer_options(path: &Path, rule_key: RuleKey) -> AnalyzerOptions {
    let options = AnalyzerOptions::default().with_file_path(path.to_str().unwrap());
    let Ok(json) = fs::read_to_string(path.with_extension("options.json")) else {
        return options;
    };
    let mut rules = AnalyzerRules::default();
    let rule = rule_key.rule_name();
    rules.push_rule(rule_key, rule_options(rule, &json));
    options.with_configuration(AnalyzerConfiguration::default().with_rules(rules))
}

/// Reads the options of `rule` from `json`.
fn rule_options(rule: &str, json: &str) -> RuleOptions {
    fn read<O: DeserializeOwned + Send + Sync + 'static>(json: &str) -> RuleOptions {
        let options: O = serde_json::from_str(json).unwrap_or_else(|e| panic!("bad options: {e}"));
        RuleOptions::new(options, None)
    }
    match rule {
        "noDirectX3Write" => read::<NoDirectX3WriteOptions>(json),
        "noHardCodedLocation" => read::<NoHardCodedLocationOptions>(json),
        "noHardCodedSchema" => read::<NoHardCodedSchemaOptions>(json),
        "noLongSqlStatement" => read::<NoLongSqlStatementOptions>(json),
        "noLongSubprogram" => read::<NoLongSubprogramOptions>(json),
        "noSecretInOutput" => read::<NoSecretInOutputOptions>(json),
        "noUnguardedTrace" => read::<NoUnguardedTraceOptions>(json),
        "noUnkeyedLargeRead" => read::<NoUnkeyedLargeReadOptions>(json),
        "useServiceAccessCheck" => read::<UseServiceAccessCheckOptions>(json),
        _ => panic!("{rule} has no options"),
    }
}

/// The diagnostic as the terminal prints it, without colours.
fn render(file_name: &str, source: &str, diagnostic: Error) -> String {
    let diagnostic = diagnostic
        .with_file_path(file_name)
        .with_file_source_code(source);
    let mut buffer = Vec::new();
    Formatter::new(&mut Termcolor(NoColor::new(&mut buffer)))
        .write_markup(markup! { {PrintDiagnostic::verbose(&diagnostic)} })
        .unwrap();
    String::from_utf8(buffer).unwrap()
}

/// Checks that an action's edit matches its tree and leaves a script that parses, and returns the new text.
fn check_action(test_case: &str, source: &str, action: &AnalyzerAction<L4gLanguage>) -> String {
    let (tree, edit) = action
        .mutation
        .clone()
        .commit_with_text_range_and_edit(true);
    let output = edit.map_or_else(|| source.to_string(), |(_, edit)| edit.new_string(source));
    assert_eq!(
        tree.to_string(),
        output,
        "{test_case}: the edit and the tree differ"
    );
    let parse = parse_l4g(&output);
    assert!(
        parse.diagnostics().is_empty()
            && !format!("{:?}", parse.syntax()).contains("missing (required)"),
        "{test_case}: the action leaves a script that does not parse:\n{output}"
    );
    output
}

/// Checks the `should (not) generate diagnostics` comment against the diagnostics.
fn check_expectation_comment(
    test_case: &str,
    file_name: &str,
    root: &L4gRoot,
    diagnostics: &[String],
) {
    let comment = root
        .syntax()
        .preorder_tokens(Direction::Next)
        .flat_map(|token| token.leading_trivia().pieces())
        .filter(|piece| piece.is_comments())
        .find_map(|piece| {
            let text = piece.text();
            if text.contains("should not generate diagnostics") {
                Some(false)
            } else if text.contains("should generate diagnostics") {
                Some(true)
            } else {
                None
            }
        });
    match comment {
        Some(expected) => assert_eq!(
            expected,
            !diagnostics.is_empty(),
            "{test_case}: the comment says the opposite of the result:\n{}",
            diagnostics.join("\n")
        ),
        None => assert!(
            !(file_name.contains("valid") && !file_name.contains("invalid")),
            "{test_case}: a valid fixture says `should not generate diagnostics` in a comment"
        ),
    }
}
