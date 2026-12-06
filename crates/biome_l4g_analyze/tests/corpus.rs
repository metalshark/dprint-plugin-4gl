//! Runs every rule, with its default options, on every `.src` file under the folder named by `L4G_CORPUS_DIR`. The
//! corpus is private (real scripts are not redistributable), so the test is `#[ignore]`d and run by hand with
//! `--ignored`; without the variable it fails.
//!
//! A file that is not valid UTF-8 and a file on which the analyzer panics are findings. A generated script (`W...`) gets
//! no signal from `analyze`, so it is run under a neutral file name to check it for panics (a web-service wrapper that
//! carries the generator's banner is still skipped), and its diagnostics are not counted. The test prints the number of diagnostics of each rule in the other scripts (counts only), then fails with
//! the report summary when anything was found;
//! `L4G_CORPUS_REPORT=<file>` also writes the per-file TSV. The report module is shared with the parser tests.

#[path = "../../biome_l4g_parser/tests/fixtures/mod.rs"]
mod fixtures;
#[path = "../../biome_l4g_parser/tests/support/report.rs"]
mod report;

use biome_analyze::{AnalysisFilter, AnalyzerOptions, ControlFlow, Never};
use biome_diagnostics::Diagnostic;
use biome_l4g_parser::parse_l4g;
use camino::Utf8PathBuf;
use report::{Category, Report};
use std::collections::BTreeMap;
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

/// The corpus folder. The test is `#[ignore]`d, so when it runs on purpose it must fail rather than pass without
/// checking anything.
fn corpus_dir() -> String {
    match std::env::var("L4G_CORPUS_DIR") {
        Ok(dir) if !dir.is_empty() => dir,
        _ => {
            panic!("L4G_CORPUS_DIR is not set: set it to the corpus folder and run with --ignored")
        }
    }
}

#[test]
#[ignore = "needs L4G_CORPUS_DIR; run with --ignored"]
fn corpus_rules_run() {
    let dir = corpus_dir();
    let paths = fixtures::files(Path::new(&dir), "src");
    assert!(!paths.is_empty(), "no .src files under {dir}");
    let mut report = Report::default();
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    for path in &paths {
        report.scanned();
        let relative = path.strip_prefix(&dir).unwrap_or(path).to_string_lossy();
        let bytes =
            fs::read(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        let Ok(text) = String::from_utf8(bytes) else {
            report.add(&relative, Category::NotUtf8, "invalid UTF-8");
            continue;
        };
        let mut found: Vec<&'static str> = Vec::new();
        let mut generated = false;
        let ran = catch_unwind(AssertUnwindSafe(|| {
            let root = parse_l4g(&text).tree();
            let file_path = Utf8PathBuf::from(path.to_string_lossy().as_ref());
            generated = biome_l4g_analyze::is_generated(&file_path, &root);
            let options = AnalyzerOptions::default().with_file_path(if generated {
                Utf8PathBuf::from("CORPUS.src")
            } else {
                file_path
            });
            biome_l4g_analyze::analyze(&root, AnalysisFilter::default(), &options, |signal| {
                if let Some(category) = signal.diagnostic().and_then(|d| d.category()) {
                    found.push(category.name());
                }
                ControlFlow::<Never>::Continue(())
            })
        }));
        match ran {
            Ok(_) if generated => {}
            Ok(_) => {
                for name in found {
                    *counts.entry(name).or_default() += 1;
                }
            }
            Err(_) => report.add(
                &relative,
                Category::AnalyzerPanicked,
                "the analyzer panicked",
            ),
        }
    }
    for (rule, count) in &counts {
        eprintln!("{rule}: {count}");
    }
    report.finish();
}
