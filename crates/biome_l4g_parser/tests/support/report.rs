//! The corpus report shared by the parser, formatter, semantic and analyzer corpus tests (the others include this file
//! by path). It only uses `std`, so every crate can compile it. A corpus run checks every file, then fails with a
//! summary: files scanned, pass count, counts by category, and the top causes grouped by first message with up to three
//! relative paths each. The paths go to the local terminal only. `L4G_CORPUS_REPORT=<file>` also writes one
//! tab-separated line per finding: path, category, cause, line (1-based line of the first diagnostic, if any).

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// How many paths are listed under each cause.
const PATHS_PER_CAUSE: usize = 3;
/// How many causes the summary lists.
const TOP_CAUSES: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Category {
    NotUtf8,
    ParseDiagnostic,
    BogusNode,
    NotLossless,
    NotIdempotent,
    TokenLoss,
    OutputDoesNotParse,
    OutputChanged,
    ModelPanicked,
    AnalyzerPanicked,
}

impl Category {
    pub const ALL: [Self; 10] = [
        Self::NotUtf8,
        Self::ParseDiagnostic,
        Self::BogusNode,
        Self::NotLossless,
        Self::NotIdempotent,
        Self::TokenLoss,
        Self::OutputDoesNotParse,
        Self::OutputChanged,
        Self::ModelPanicked,
        Self::AnalyzerPanicked,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::NotUtf8 => "not UTF-8",
            Self::ParseDiagnostic => "parse diagnostic",
            Self::BogusNode => "bogus node",
            Self::NotLossless => "not lossless",
            Self::NotIdempotent => "not idempotent",
            Self::TokenLoss => "token loss",
            Self::OutputDoesNotParse => "output does not parse",
            Self::OutputChanged => "output changed",
            Self::ModelPanicked => "model panicked",
            Self::AnalyzerPanicked => "analyzer panicked",
        }
    }
}

/// One problem in one file. `path` is relative to the corpus folder; `cause` is the first message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub path: String,
    pub category: Category,
    pub cause: String,
    pub line: Option<usize>,
}

#[derive(Debug, Default)]
pub struct Report {
    scanned: usize,
    findings: Vec<Finding>,
}

/// The 1-based line of the byte `offset` in `text`.
pub fn line_at(text: &str, offset: usize) -> usize {
    let end = offset.min(text.len());
    text.as_bytes()[..end].split(|b| *b == b'\n').count()
}

impl Report {
    /// Records that one file was checked.
    pub fn scanned(&mut self) {
        self.scanned += 1;
    }

    pub fn add(&mut self, path: &str, category: Category, cause: &str) {
        self.add_at(path, category, cause, None);
    }

    /// Like `add`, with the 1-based line of the first diagnostic.
    pub fn add_at(&mut self, path: &str, category: Category, cause: &str, line: Option<usize>) {
        self.findings.push(Finding {
            path: path.to_string(),
            category,
            cause: cause.replace(['\t', '\n', '\r'], " "),
            line,
        });
    }

    /// Drops the findings of the named files (the known failures list).
    pub fn ignore_paths(&mut self, known: &[String]) {
        self.findings.retain(|f| !known.contains(&f.path));
    }

    pub fn is_clean(&self) -> bool {
        self.findings.is_empty()
    }

    /// Files with no finding.
    pub fn passed(&self) -> usize {
        let mut failing: Vec<&str> = self.findings.iter().map(|f| f.path.as_str()).collect();
        failing.sort_unstable();
        failing.dedup();
        self.scanned.saturating_sub(failing.len())
    }

    /// The summary: totals, counts by category (findings, so a file can count in more than one), and the most
    /// common causes with up to three paths each.
    pub fn summary(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "corpus: {} files scanned, {} passed, {} failing",
            self.scanned,
            self.passed(),
            self.scanned - self.passed()
        );
        for category in Category::ALL {
            let n = self
                .findings
                .iter()
                .filter(|f| f.category == category)
                .count();
            if n > 0 {
                let _ = writeln!(out, "  {}: {n}", category.label());
            }
        }
        let mut groups: BTreeMap<(Category, &str), Vec<&str>> = BTreeMap::new();
        for f in &self.findings {
            groups
                .entry((f.category, f.cause.as_str()))
                .or_default()
                .push(f.path.as_str());
        }
        let mut groups: Vec<_> = groups.into_iter().collect();
        groups.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
        if !groups.is_empty() {
            let _ = writeln!(out, "top causes:");
        }
        for ((category, cause), paths) in groups.into_iter().take(TOP_CAUSES) {
            let _ = writeln!(out, "  {} x {}: {cause}", paths.len(), category.label());
            for path in paths.iter().take(PATHS_PER_CAUSE) {
                let _ = writeln!(out, "      {path}");
            }
        }
        out
    }

    /// One line per finding: path, category, cause, line (empty without a position).
    pub fn tsv(&self) -> String {
        let mut out = String::new();
        for f in &self.findings {
            let line = f.line.map_or_else(String::new, |n| n.to_string());
            let _ = writeln!(
                out,
                "{}\t{}\t{}\t{line}",
                f.path,
                f.category.label(),
                f.cause
            );
        }
        out
    }

    /// Writes the TSV when `L4G_CORPUS_REPORT` names a file, prints the summary and fails when anything was found.
    pub fn finish(&self) {
        if let Ok(file) = std::env::var("L4G_CORPUS_REPORT")
            && !file.is_empty()
        {
            std::fs::write(&file, self.tsv())
                .unwrap_or_else(|e| panic!("cannot write {file}: {e}"));
        }
        eprint!("{}", self.summary());
        assert!(self.is_clean(), "the corpus has findings (summary above)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Report {
        let mut report = Report::default();
        for _ in 0..6 {
            report.scanned();
        }
        for p in ["a.src", "b.src", "c.src", "d.src"] {
            report.add(p, Category::ParseDiagnostic, "expected End");
        }
        report.add("e.src", Category::ParseDiagnostic, "expected Next");
        report.add("e.src", Category::NotIdempotent, "second pass differs");
        report
    }

    #[test]
    fn groups_by_first_message_and_counts_files() {
        let report = sample();
        assert_eq!(report.passed(), 1);
        let summary = report.summary();
        assert!(summary.starts_with("corpus: 6 files scanned, 1 passed, 5 failing"));
        assert!(summary.contains("  parse diagnostic: 5"));
        assert!(summary.contains("  not idempotent: 1"));
        assert!(summary.contains("  4 x parse diagnostic: expected End"));
        // Only three paths per cause.
        assert!(summary.contains("a.src") && summary.contains("c.src"));
        assert!(!summary.contains("d.src"));
        // The biggest cause comes first.
        assert!(summary.find("expected End") < summary.find("expected Next"));
    }

    #[test]
    fn tsv_has_one_line_per_finding_and_known_paths_are_dropped() {
        let mut report = sample();
        assert_eq!(report.tsv().lines().count(), 6);
        assert!(
            report
                .tsv()
                .contains("e.src\tnot idempotent\tsecond pass differs")
        );
        report.ignore_paths(&["e.src".to_string()]);
        assert_eq!(report.tsv().lines().count(), 4);
    }

    #[test]
    fn line_at_counts_lines_from_one() {
        assert_eq!(line_at("a\nb\nc", 0), 1);
        assert_eq!(line_at("a\nb\nc", 2), 2);
        assert_eq!(line_at("a\nb\nc", 99), 3);
    }

    #[test]
    fn clean_report_is_clean() {
        let mut report = Report::default();
        report.scanned();
        assert!(report.is_clean());
        assert_eq!(report.passed(), 1);
    }
}
