//! End-to-end wiring of the analyzer, with one rule that exists only in these tests.
//!
//! The test rule borrows the category of an existing diagnostic (a category is a fixed table in
//! `biome_diagnostics_categories`) and is registered only here, never in [`crate::METADATA`]. It reads the semantic model
//! through [`crate::services::semantic::Semantic`], so the tests cover the registry, the services module, suppression
//! comments and the analyzer entry point.

use crate::run;
use crate::services::semantic::Semantic;
use biome_analyze::{
    AnalysisFilter, AnalyzerOptions, ControlFlow, MetadataRegistry, Never, Rule, RuleDiagnostic,
    RuleRegistryBuilder, context::RuleContext, declare_category, declare_lint_group,
    declare_lint_rule,
};
use biome_console::markup;
use biome_diagnostics::Diagnostic;
use biome_l4g_parser::parse_l4g;
use biome_l4g_syntax::{L4gDatabaseStatement, L4gLanguage};
use biome_rowan::{AstNode, TextRange};

mod wiring {
    use super::*;

    pub mod suspicious {
        use super::*;

        pub mod no_debugger {
            use super::*;

            declare_lint_rule! {
                /// Test-only: reports a database statement whose alias has no declared table.
                pub NoDebugger {
                    version: "next",
                    name: "noDebugger",
                    language: "l4g",
                    recommended: false,
                }
            }

            impl Rule for NoDebugger {
                type Query = Semantic<L4gDatabaseStatement>;
                type State = TextRange;
                type Signals = Option<Self::State>;
                type Options = ();

                fn run(ctx: &RuleContext<Self>) -> Self::Signals {
                    let node = ctx.query();
                    let model = ctx.model();
                    let alias = node.alias()?;
                    if model
                        .aliases()
                        .iter()
                        .any(|a| a.name == alias && a.resolved.is_some())
                    {
                        return None;
                    }
                    Some(node.syntax().text_trimmed_range())
                }

                fn diagnostic(
                    _: &RuleContext<Self>,
                    range: &Self::State,
                ) -> Option<RuleDiagnostic> {
                    Some(RuleDiagnostic::new(
                        rule_category!(),
                        *range,
                        markup! { "The alias has no declared table." },
                    ))
                }
            }
        }

        declare_lint_group! {
            pub Suspicious {
                name: "suspicious",
                rules: [self::no_debugger::NoDebugger,]
            }
        }
    }

    declare_category! {
        pub Lint {
            kind: Lint,
            language: L4gLanguage,
            groups: [self::suspicious::Suspicious,]
        }
    }
}

/// Runs the test rule over `source` and returns the start offsets of its diagnostics.
fn diagnostics(source: &str) -> Vec<usize> {
    let parse = parse_l4g(source);
    assert!(parse.diagnostics().is_empty(), "{:?}", parse.diagnostics());
    let root = biome_l4g_syntax::L4gRoot::cast(parse.syntax()).unwrap();
    let options = AnalyzerOptions::default();
    let mut starts = Vec::new();
    let mut metadata = MetadataRegistry::default();
    {
        use biome_analyze::RegistryVisitor;
        metadata.record_category::<wiring::Lint>();
    }
    let (_, errors) = run(
        &root,
        AnalysisFilter::default(),
        |_| {},
        &options,
        &metadata,
        |registry: &mut RuleRegistryBuilder<'_, L4gLanguage>| {
            use biome_analyze::RegistryVisitor;
            registry.record_category::<wiring::Lint>();
        },
        |signal| {
            if let Some(diagnostic) = signal.diagnostic() {
                starts.push(usize::from(diagnostic.location().span.unwrap().start()));
            }
            ControlFlow::<Never>::Continue(())
        },
    );
    assert!(errors.is_empty());
    starts
}

#[test]
fn a_rule_reads_the_semantic_model_through_the_service() {
    let found = diagnostics("Local File TBLA [ABC]\nRead [ABC]KEY1 = 1\nRead [QQQ]KEY1 = 1\n");
    assert_eq!(found, vec![41]);
}

#[test]
fn a_biome_ignore_comment_after_a_hash_suppresses_the_diagnostic() {
    let source = "Local File TBLA [ABC]\n# biome-ignore lint/suspicious/noDebugger: the alias is declared elsewhere\nRead [QQQ]KEY1 = 1\n";
    assert!(diagnostics(source).is_empty());
}

#[test]
fn a_comment_for_another_rule_does_not_suppress() {
    let source = "Local File TBLA [ABC]\n# biome-ignore lint/suspicious/noOtherThing: reason\nRead [QQQ]KEY1 = 1\n";
    // The rule still reports, and the comment for an unknown rule is reported too.
    assert_eq!(diagnostics(source).len(), 2);
}

#[test]
fn a_file_level_ignore_suppresses_the_whole_file() {
    let source = "# biome-ignore-all lint/suspicious/noDebugger: generated\nRead [QQQ]KEY1 = 1\nRead [RRR]KEY1 = 1\n";
    assert!(diagnostics(source).is_empty());
}

#[test]
fn a_range_ignore_suppresses_only_the_lines_between_start_and_end() {
    let source = "Local File TBLA [ABC]\n# biome-ignore-start lint/suspicious/noDebugger: moved\nRead [QQQ]KEY1 = 1\n# biome-ignore-end lint/suspicious/noDebugger: moved\nRead [RRR]KEY1 = 1\n";
    assert_eq!(diagnostics(source), vec![source.rfind("Read").unwrap()]);
}

#[test]
fn every_rule_runs_in_linear_time_on_a_large_script() {
    let units = if cfg!(debug_assertions) {
        1_000
    } else {
        20_000
    };
    let mut source = String::from("# Header\nLocal Char SQLTEXT(250)\n");
    for index in 0..units {
        source.push_str(&format!(
            "SQLTEXT += \" and c{index} = 1\"\nExecsql From \"5\" Sql SQLTEXT\n"
        ));
    }
    source.push_str("End\n");
    for index in 0..units {
        source.push_str(&format!(
            "Subprog P{index}(ARG)\n  Value Char ARG\n  Local File TBLA [ALI]\n  Local Char SQLTEXT(250), MISSPELT{index}(10)\n  SQLTEXT = \"update TBLA set C = NULL where K = '\" + ARG + \"'\"\n  Execsql From \"5\" Sql SQLTEXT\n  Openo ARG, 0 Using [OUT]\n  If ARG = \"\"\n    Return\n  Endif\n  MISSPELD{index} = 1\n  Read [ALI]KEY1 = ARG\n  Write [ALI]\n  Gosub SHOW\n  Gosub OWN{index}\nEnd\n$OWN{index}\n  Read [ALI]KEY1 = ARG\n  Return\n"
        ));
    }
    source.push_str("$SHOW\n  Read [ALI]KEY1 = ARG\n  Return\n");
    let parse = parse_l4g(&source);
    assert!(parse.diagnostics().is_empty(), "{:?}", parse.diagnostics());
    let root = biome_l4g_syntax::L4gRoot::cast(parse.syntax()).unwrap();
    let options = AnalyzerOptions::default();
    let start = std::time::Instant::now();
    let mut count = 0usize;
    let (_, errors) = crate::analyze(&root, AnalysisFilter::default(), &options, |signal| {
        count += usize::from(signal.diagnostic().is_some());
        ControlFlow::<Never>::Continue(())
    });
    let elapsed = start.elapsed();
    assert!(errors.is_empty());
    assert!(count > units, "{count} diagnostics");
    assert!(
        elapsed < std::time::Duration::from_secs(30),
        "the analyzer took {elapsed:?}"
    );
}

#[test]
fn spelling_distance_matches_full_levenshtein_through_two_edits() {
    fn distance(a: &str, b: &str) -> usize {
        let mut row: Vec<_> = (0..=b.chars().count()).collect();
        for (i, ca) in a.chars().enumerate() {
            let mut diagonal = row[0];
            row[0] = i + 1;
            for (j, cb) in b.chars().enumerate() {
                let old = row[j + 1];
                row[j + 1] = (old + 1)
                    .min(row[j] + 1)
                    .min(diagonal + usize::from(ca != cb));
                diagonal = old;
            }
        }
        row[b.chars().count()]
    }
    let names: Vec<String> = (1..128)
        .map(|mut n| {
            let mut word = String::new();
            while n > 1 {
                word.push(if n % 2 == 0 { 'a' } else { 'é' });
                n /= 2;
            }
            word
        })
        .collect();
    for a in &names {
        for b in &names {
            assert_eq!(
                crate::spelling_distance(a, b, false),
                distance(a, b).min(3),
                "{a} / {b}"
            );
        }
    }
    assert_eq!(crate::spelling_distance("aBCé", "AbcÉ", true), 1);
    assert_eq!(crate::spelling_distance("aBCé", "AbcÉ", false), 3);
}
