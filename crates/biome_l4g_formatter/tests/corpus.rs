//! Formats every `.src` file under the folder named by `L4G_CORPUS_DIR`. The corpus lives outside the fork (real
//! scripts are not redistributable). The test is `#[ignore]`d, so it is reported as ignored in a normal run;
//! run it with `--ignored` and `L4G_CORPUS_DIR` set. Without the variable it fails.
//!
//! The files are read strictly as UTF-8: a file that is not valid UTF-8 fails the test. For each file: the input
//! parses without diagnostics or bogus nodes, formatting is idempotent, formatting keeps the case-exact token stream
//! and the comments (apart from what an option re-cases and the comment rule), the output parses cleanly, and the
//! comment counts of input and output agree. Every file is checked, then the test fails with a summary (counts by
//! category, top causes with example paths); `L4G_CORPUS_REPORT=<file>` also writes the per-file TSV. With `L4G_CORPUS_SNAPSHOT_DIR=<dir>` the output under
//! every option pass is also written to `<dir>/<pass>/<path>` when missing and compared otherwise.

#[path = "common/files.rs"]
mod files;
#[path = "common/passes.rs"]
mod passes;
#[path = "../../biome_l4g_parser/tests/support/report.rs"]
mod report;
#[path = "common/tree.rs"]
mod tree;

use biome_diagnostics::PrintDescription;
use biome_l4g_formatter::{L4gFormatOptions, format};
use biome_l4g_parser::parse_l4g;
use biome_l4g_syntax::L4gSyntaxNode;
use biome_rowan::{Direction, SyntaxKind};
use report::{Category, Report};
use std::fs;
use std::path::Path;

/// The corpus folder. The corpus test is `#[ignore]`d, so when it runs on purpose it must fail rather
/// than pass without checking anything.
fn corpus_dir() -> String {
    match std::env::var("L4G_CORPUS_DIR") {
        Ok(dir) if !dir.is_empty() => dir,
        _ => {
            panic!("L4G_CORPUS_DIR is not set: set it to the corpus folder and run with --ignored")
        }
    }
}

fn comment_count(root: &L4gSyntaxNode) -> usize {
    root.descendants_tokens(Direction::Next)
        .flat_map(|t| {
            t.leading_trivia()
                .pieces()
                .chain(t.trailing_trivia().pieces())
                .collect::<Vec<_>>()
        })
        .filter(|p| p.is_comments())
        .count()
}

/// Formats a text that parses cleanly.
fn format_clean(options: &L4gFormatOptions, text: &str) -> String {
    format(options.clone(), &parse_l4g(text).syntax()).expect("the formatter does not fail")
}

/// The first message of a parse failure, or `None` when the text parses cleanly.
fn parse_problem(text: &str) -> Option<(Category, String, Option<usize>)> {
    let parsed = parse_l4g(text);
    if let Some(d) = parsed.diagnostics().first() {
        let line = d
            .span()
            .map(|span| report::line_at(text, usize::from(span.start())));
        return Some((
            Category::ParseDiagnostic,
            PrintDescription(d).to_string(),
            line,
        ));
    }
    let bogus = parsed
        .syntax()
        .descendants()
        .find(|n| n.kind().is_bogus())?;
    Some((Category::BogusNode, format!("{:?}", bogus.kind()), None))
}

/// What `snapshot` did with one output.
enum Snapshot {
    Written,
    Same,
    Changed,
}

/// Writes `output` to `<dir>/<pass>/<rel>` when that file does not exist, otherwise compares it with the file.
fn snapshot(dir: &Path, pass: &str, rel: &str, output: &str) -> Snapshot {
    let path = dir.join(pass).join(rel.trim_start_matches('/'));
    match fs::read(&path) {
        Ok(old) if old == output.as_bytes() => Snapshot::Same,
        Ok(_) => Snapshot::Changed,
        Err(_) => {
            let parent = path.parent().expect("a snapshot path has a parent");
            fs::create_dir_all(parent)
                .and_then(|()| fs::write(&path, output))
                .unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));
            Snapshot::Written
        }
    }
}

/// Set `L4G_CORPUS_SNAPSHOT_DIR=<dir>` to pin the formatted output of every file under every option pass:
/// missing files are written, existing ones are compared and a difference is an "output changed" finding.
#[test]
#[ignore = "needs L4G_CORPUS_DIR; run with --ignored"]
fn corpus_formats_idempotently_and_keeps_the_tokens() {
    let dir = corpus_dir();
    let files = files::collect_src(Path::new(&dir));
    assert!(!files.is_empty(), "no .src files under {dir}");
    let options = L4gFormatOptions::default();
    let mut report = Report::default();
    let snapshot_dir = std::env::var("L4G_CORPUS_SNAPSHOT_DIR")
        .ok()
        .filter(|dir| !dir.is_empty());
    let passes = passes::option_passes();
    let (mut written, mut compared) = (0usize, 0usize);
    for file in &files {
        report.scanned();
        let rel = file
            .strip_prefix(&dir)
            .unwrap_or(file)
            .to_string_lossy()
            .into_owned();
        let bytes =
            fs::read(file).unwrap_or_else(|e| panic!("cannot read {}: {e}", file.display()));
        let Ok(text) = String::from_utf8(bytes) else {
            report.add(&rel, Category::NotUtf8, "invalid UTF-8");
            continue;
        };
        if let Some((category, cause, line)) = parse_problem(&text) {
            report.add_at(&rel, category, &cause, line);
            continue;
        }
        let before = parse_l4g(&text);
        let once = format_clean(&options, &text);
        let twice = format_clean(&options, &once);
        if once != twice {
            report.add(
                &rel,
                Category::NotIdempotent,
                "a second format pass changes the output",
            );
        }
        let after = parse_l4g(&once);
        if let Some((_, cause, _)) = parse_problem(&once) {
            report.add(&rel, Category::OutputDoesNotParse, &cause);
        }
        if comment_count(&before.syntax()) != comment_count(&after.syntax()) {
            report.add(&rel, Category::TokenLoss, "comment count changed");
        }
        let (a, b) = (
            tree::tree_key(&before.syntax(), &options),
            tree::tree_key(&after.syntax(), &options),
        );
        if a != b {
            let i = a
                .iter()
                .zip(&b)
                .position(|(x, y)| x != y)
                .unwrap_or(a.len().min(b.len()));
            let word = |k: Option<&String>| {
                k.and_then(|s| s.split_whitespace().next())
                    .unwrap_or("end of tree")
                    .to_string()
            };
            report.add(
                &rel,
                Category::TokenLoss,
                &format!(
                    "token stream differs: {} became {}",
                    word(a.get(i)),
                    word(b.get(i))
                ),
            );
        }
        if let Some(dir) = &snapshot_dir {
            for (pass, pass_options) in &passes {
                let output = format_clean(pass_options, &text);
                match snapshot(Path::new(dir), pass, &rel, &output) {
                    Snapshot::Written => written += 1,
                    Snapshot::Same => compared += 1,
                    Snapshot::Changed => {
                        compared += 1;
                        report.add(
                            &rel,
                            Category::OutputChanged,
                            &format!("output differs from the snapshot under {pass}"),
                        );
                    }
                }
            }
        }
    }
    if snapshot_dir.is_some() {
        eprintln!("snapshot: {written} written, {compared} compared");
    }
    report.finish();
}
