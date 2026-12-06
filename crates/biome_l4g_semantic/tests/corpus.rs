//! Builds the semantic model of every `.src` file under the folder named by `L4G_CORPUS_DIR`. The corpus is private
//! (real scripts are not redistributable), so the test is `#[ignore]`d and run by hand with `--ignored`; without the
//! variable it fails.
//!
//! A file that is not valid UTF-8 and a file whose model panics are findings. The test prints the totals of the models
//! it built, then fails with the report summary when anything was found; `L4G_CORPUS_REPORT=<file>` also writes the
//! per-file TSV. The report module is shared with the parser and formatter tests.

#[path = "../../biome_l4g_parser/tests/fixtures/mod.rs"]
mod fixtures;
#[path = "../../biome_l4g_parser/tests/support/report.rs"]
mod report;

use biome_l4g_parser::parse_l4g;
use biome_l4g_semantic::events::{Access, RefContext};
use biome_l4g_semantic::{SemanticModel, semantic_model};
use biome_l4g_syntax::L4gRoot;
use biome_rowan::AstNode;
use report::{Category, Report};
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

#[derive(Default, Debug)]
struct Totals {
    files: usize,
    parse_diagnostics: usize,
    units: usize,
    non_empty_units: usize,
    declarations: usize,
    references: usize,
    unresolved: usize,
    unresolved_normal: usize,
    unresolved_database_clause: usize,
    unresolved_command: usize,
    writes: usize,
    aliases: usize,
    table_accesses: usize,
    accesses_unknown_table: usize,
    labels: usize,
    calls: usize,
    sql_statements: usize,
    sql_unbalanced: usize,
    sql_unresolved: usize,
    sql_marked: usize,
}

impl Totals {
    fn add(&mut self, model: &SemanticModel, parse_diagnostics: usize) {
        self.files += 1;
        self.parse_diagnostics += parse_diagnostics;
        self.units += model.units().len();
        self.non_empty_units += model.units().iter().filter(|u| !u.is_empty()).count();
        self.declarations += model.bindings().len();
        self.references += model.references().len();
        for reference in model.references().iter().filter(|r| r.is_unresolved()) {
            self.unresolved += 1;
            match reference.context {
                RefContext::Normal => self.unresolved_normal += 1,
                RefContext::DatabaseClause => self.unresolved_database_clause += 1,
                RefContext::Command => self.unresolved_command += 1,
            }
        }
        self.writes += model
            .references()
            .iter()
            .filter(|r| r.access != Access::Read)
            .count();
        self.aliases += model.aliases().len();
        self.table_accesses += model.table_accesses().len();
        self.accesses_unknown_table += model
            .table_accesses()
            .iter()
            .filter(|a| a.table.is_none())
            .count();
        self.labels += model.labels().len();
        self.calls += model.calls().len();
        let sql = model.sql_statements();
        self.sql_statements += sql.len();
        self.sql_unbalanced += sql.iter().filter(|s| !s.tokens.balanced).count();
        self.sql_unresolved += sql.iter().filter(|s| s.facts.unresolved).count();
        self.sql_marked += sql.iter().filter(|s| s.marked).count();
    }
}

#[test]
#[ignore = "needs L4G_CORPUS_DIR; run with --ignored"]
fn corpus_models_build() {
    let dir = corpus_dir();
    let paths = fixtures::files(Path::new(&dir), "src");
    assert!(!paths.is_empty(), "no .src files under {dir}");
    let mut report = Report::default();
    let mut totals = Totals::default();
    for path in &paths {
        report.scanned();
        let relative = path.strip_prefix(&dir).unwrap_or(path).to_string_lossy();
        let bytes =
            fs::read(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        let Ok(text) = String::from_utf8(bytes) else {
            report.add(&relative, Category::NotUtf8, "invalid UTF-8");
            continue;
        };
        let built = catch_unwind(AssertUnwindSafe(|| {
            let parse = parse_l4g(&text);
            let root = L4gRoot::cast(parse.syntax()).expect("a root");
            (semantic_model(&root), parse.diagnostics().len())
        }));
        match built {
            Ok((model, diagnostics)) => totals.add(&model, diagnostics),
            Err(_) => report.add(&relative, Category::ModelPanicked, "the model panicked"),
        }
    }
    eprintln!("{totals:#?}");
    report.finish();
}
