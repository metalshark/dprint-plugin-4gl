//! Fixture coverage. Every node kind has a formatter, so every node kind must appear in the tree of at least one spec
//! input; a node whose formatter never runs passes every other test. And every fixture that holds a carriage return is
//! marked `-text` in `.gitattributes`.

#[path = "common/files.rs"]
mod files;

use biome_l4g_parser::parse_l4g;
use biome_l4g_syntax::L4gSyntaxKind;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The node kinds, lists and bogus nodes: the generated kinds from `L4G_ROOT` on, less the generic bogus kind that
/// the grammar defines and the parser replaces with the specific bogus kinds.
fn node_kinds() -> impl Iterator<Item = L4gSyntaxKind> {
    (L4gSyntaxKind::L4G_ROOT as u16..L4gSyntaxKind::__LAST as u16)
        .map(L4gSyntaxKind::from)
        .filter(|kind| *kind != L4gSyntaxKind::L4G_BOGUS)
}

#[test]
fn every_node_kind_appears_in_a_spec_input() {
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/specs/l4g");
    let inputs = files::collect_src(&specs);
    assert!(
        !inputs.is_empty(),
        "no spec inputs under {}",
        specs.display()
    );
    let mut seen = BTreeSet::new();
    for file in &inputs {
        let text = std::fs::read_to_string(file).expect("readable spec file");
        seen.extend(parse_l4g(&text).syntax().descendants().map(|n| n.kind()));
    }
    let missing: Vec<_> = node_kinds().filter(|kind| !seen.contains(kind)).collect();
    assert!(
        missing.is_empty(),
        "node kinds that no spec input contains (add a minimal spec): {missing:#?}"
    );
}

/// Every file under `dir`, whatever its name.
fn all_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        .flatten()
    {
        let path = entry.path();
        if path.is_dir() {
            all_files(&path, out);
        } else {
            out.push(path);
        }
    }
}

/// A fixture with a carriage return must keep its bytes, so `.gitattributes` must mark it `-text`; otherwise git's own
/// guess decides what a checkout does to it.
#[test]
fn every_fixture_with_a_carriage_return_is_marked_not_text() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the crate is in a workspace");
    let root = crates
        .parent()
        .expect("the crates folder is in the workspace");
    let mut files = Vec::new();
    all_files(&crates.join("biome_l4g_formatter/tests/specs"), &mut files);
    all_files(
        &crates.join("biome_l4g_parser/tests/l4g_test_suite"),
        &mut files,
    );
    files.retain(|file| {
        std::fs::read(file)
            .expect("readable fixture")
            .contains(&b'\r')
    });
    assert!(!files.is_empty(), "no fixture has a carriage return");
    let output = std::process::Command::new("git")
        .args(["check-attr", "text", "--"])
        .args(&files)
        .current_dir(root)
        .output()
        .expect("git runs");
    assert!(output.status.success(), "git check-attr failed");
    let report = String::from_utf8(output.stdout).expect("UTF-8 output");
    let wrong: Vec<_> = report
        .lines()
        .filter(|line| !line.ends_with(": text: unset"))
        .collect();
    assert!(
        wrong.is_empty(),
        "fixtures with a carriage return that .gitattributes does not mark -text: {wrong:#?}"
    );
    assert_eq!(report.lines().count(), files.len());
}
