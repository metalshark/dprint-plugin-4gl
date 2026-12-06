//! Parses every `.src` file under the folder named by `L4G_CORPUS_DIR`. The corpus is private (real scripts are not
//! redistributable), so these tests never run in the public CI: they are `#[ignore]`d, reported as ignored in a normal
//! run, and are run by hand with `--ignored` and `L4G_CORPUS_DIR` set. Without the variable they fail.
//!
//! Current counts, from the last local run: the parser accepts 38,665 of the 38,672 valid UTF-8 files of the private
//! corpus and rebuilds the text of every file it parses.
//!
//! `L4G_CORPUS_KNOWN_FAILURES` may name a file outside the fork that lists, one per line, the paths (relative to the
//! corpus folder) that are expected to fail; they are reported but do not fail the test.
//!
//! Every file is checked, then the test fails with a summary (counts by category, top causes with example paths);
//! `L4G_CORPUS_REPORT=<file>` also writes the per-file TSV. The report module is shared with the formatter, semantic
//! and analyzer tests.

mod fixtures;
mod invariants;
#[path = "support/report.rs"]
mod report;

use biome_diagnostics::PrintDescription;
use biome_l4g_parser::parse_l4g;
use biome_rowan::{Direction, SyntaxKind, TextRange};
use report::{Category, Report};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// The most diagnostics one mutant of a clean file may produce. One mutation breaks one place, so more than this
/// would be a cascade. The test prints the largest value it sees.
const MUTANT_DIAGNOSTIC_BOUND: usize = 64;

/// The corpus folder. The corpus tests are `#[ignore]`d, so when they run on purpose they must fail
/// rather than pass without checking anything.
fn corpus_dir() -> String {
    match std::env::var("L4G_CORPUS_DIR") {
        Ok(dir) if !dir.is_empty() => dir,
        _ => {
            panic!("L4G_CORPUS_DIR is not set: set it to the corpus folder and run with --ignored")
        }
    }
}

fn known_failures() -> BTreeSet<String> {
    std::env::var("L4G_CORPUS_KNOWN_FAILURES")
        .ok()
        .and_then(|path| fs::read_to_string(path).ok())
        .map_or_else(BTreeSet::new, |text| {
            text.lines().map(|l| l.trim().to_string()).collect()
        })
}

/// Reads the corpus strictly: the files that are valid UTF-8 as `(path, text)`, and the paths that are not.
fn read_corpus(dir: &str) -> (Vec<(PathBuf, String)>, Vec<PathBuf>) {
    let paths = fixtures::files(Path::new(dir), "src");
    assert!(!paths.is_empty(), "no .src files under {dir}");
    let (mut texts, mut not_utf8) = (Vec::new(), Vec::new());
    for path in paths {
        let bytes =
            fs::read(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        match String::from_utf8(bytes) {
            Ok(text) => texts.push((path, text)),
            Err(_) => not_utf8.push(path),
        }
    }
    (texts, not_utf8)
}

fn relative(dir: &str, path: &Path) -> String {
    path.strip_prefix(dir)
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}

#[test]
#[ignore = "needs L4G_CORPUS_DIR; run with --ignored"]
fn corpus_parses_clean() {
    let dir = corpus_dir();
    let known: Vec<String> = known_failures().into_iter().collect();
    let (texts, not_utf8) = read_corpus(&dir);
    let mut report = Report::default();
    for path in &not_utf8 {
        report.scanned();
        report.add(&relative(&dir, path), Category::NotUtf8, "invalid UTF-8");
    }
    for (path, text) in &texts {
        report.scanned();
        let rel = relative(&dir, path);
        let parsed = parse_l4g(text);
        if let Some(first) = parsed.diagnostics().first() {
            let line = first
                .span()
                .map(|span| report::line_at(text, usize::from(span.start())));
            report.add_at(
                &rel,
                Category::ParseDiagnostic,
                &PrintDescription(first).to_string(),
                line,
            );
        }
        if let Some(node) = parsed.syntax().descendants().find(|n| n.kind().is_bogus()) {
            report.add(&rel, Category::BogusNode, &format!("{:?}", node.kind()));
        }
        if parsed.syntax().text_with_trivia().to_string() != *text {
            report.add(
                &rel,
                Category::NotLossless,
                "tree text differs from the source",
            );
        }
    }
    report.ignore_paths(&known);
    report.finish();
}

/// The closer words that end a block: a subset of the keyword words, checked by a test below.
const CLOSERS: [&str; 7] = ["endif", "next", "wend", "endcase", "until", "end", "else"];

/// The mutants of a source: one closer deleted (first, middle and last), one token deleted and one line deleted at
/// three places each. Each is `(name, text)`.
fn mutants(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let join = |skip: usize| -> String {
        lines
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != skip)
            .map(|(_, l)| *l)
            .collect()
    };
    let closers: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| {
            let word = line
                .trim_start()
                .split(|c: char| !c.is_ascii_alphabetic())
                .next()
                .unwrap_or("");
            CLOSERS.iter().any(|c| word.eq_ignore_ascii_case(c))
        })
        .map(|(i, _)| i)
        .collect();
    for (label, index) in [
        ("first", 0),
        ("middle", closers.len() / 2),
        ("last", closers.len().saturating_sub(1)),
    ] {
        if let Some(&line) = closers.get(index) {
            out.push((format!("closer {label} (line {})", line + 1), join(line)));
        }
    }
    for (label, numerator) in [("quarter", 1), ("half", 2), ("three quarters", 3)] {
        if !lines.is_empty() {
            let line = lines.len() * numerator / 4;
            out.push((format!("line {label} (line {})", line + 1), join(line)));
        }
    }
    let tokens: Vec<TextRange> = parse_l4g(text)
        .syntax()
        .descendants_tokens(Direction::Next)
        .filter(|t| {
            t.kind() != biome_l4g_syntax::L4gSyntaxKind::EOF && !t.text_trimmed().is_empty()
        })
        .map(|t| t.text_trimmed_range())
        .collect();
    for (label, numerator) in [("quarter", 1), ("half", 2), ("three quarters", 3)] {
        if let Some(range) = tokens.get(tokens.len() * numerator / 4) {
            let (start, end) = (usize::from(range.start()), usize::from(range.end()));
            out.push((
                format!("token {label} (offset {start})"),
                format!("{}{}", &text[..start], &text[end..]),
            ));
        }
    }
    out
}

/// Deleting one closer, token or line from a clean file never panics, never loses text, and stays under a bound.
#[test]
#[ignore = "needs L4G_CORPUS_DIR; run with --ignored"]
fn mutated_corpus_files_stay_lossless_and_bounded() {
    let dir = corpus_dir();
    let (texts, _) = read_corpus(&dir);
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let results: Vec<(usize, usize, String)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|thread| {
                let (dir, texts) = (&dir, &texts);
                scope.spawn(move || {
                    let (mut count, mut most, mut most_name) = (0, 0, String::new());
                    for (path, text) in texts.iter().skip(thread).step_by(threads) {
                        for (name, mutant) in mutants(text) {
                            let what = || format!("{} with {name}", relative(dir, path));
                            let parsed = invariants::check(&mutant, &what);
                            let n = parsed.diagnostics().len();
                            assert!(
                                n <= MUTANT_DIAGNOSTIC_BOUND,
                                "{n} diagnostics (bound {MUTANT_DIAGNOSTIC_BOUND}): {}",
                                what()
                            );
                            count += 1;
                            if n > most {
                                (most, most_name) = (n, what());
                            }
                        }
                    }
                    (count, most, most_name)
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("a mutant failed"))
            .collect()
    });
    let count: usize = results.iter().map(|r| r.0).sum();
    let (most, most_name) = results
        .iter()
        .map(|r| (r.1, r.2.clone()))
        .max()
        .unwrap_or_default();
    eprintln!(
        "mutants: {count}; most diagnostics from one mutant: {most} ({most_name}); bound {MUTANT_DIAGNOSTIC_BOUND}"
    );
}

#[test]
fn closers_are_keywords_of_the_word_table() {
    for closer in CLOSERS {
        assert!(
            biome_l4g_syntax::L4gSyntaxKind::from_keyword(closer).is_some(),
            "{closer} is not a keyword"
        );
    }
}
