//! Fixture coverage, run as a test: every node kind of the generated kinds appears in a snapshot, and `ok/` and `err/`
//! mirror each other.

mod fixtures;

use biome_l4g_syntax::L4gSyntaxKind;
use fixtures::files;
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

/// Kinds the parser never builds (see `err/README.md`): the generic bogus kind, which the grammar defines and the
/// parser replaces with the specific bogus kinds.
const NEVER_BUILT: &[L4gSyntaxKind] = &[L4gSyntaxKind::L4G_BOGUS];

/// The spec tree: `ok/` and `err/` under `tests/l4g_test_suite`, resolved when the test runs.
fn suite(side: &str) -> PathBuf {
    let root = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR is set when running cargo tests");
    PathBuf::from(root).join("tests/l4g_test_suite").join(side)
}

/// The text of every snapshot under one side of the spec tree, joined together.
fn snapshots(side: &str) -> String {
    let paths = files(&suite(side), "src.snap");
    assert!(!paths.is_empty(), "no snapshots under {side}");
    paths
        .iter()
        .map(|path| fs::read_to_string(path).expect("readable UTF-8 snapshot"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The node kinds, lists and bogus nodes: the generated kinds from `L4G_ROOT` on.
fn node_kinds() -> impl Iterator<Item = L4gSyntaxKind> {
    (L4gSyntaxKind::L4G_ROOT as u16..L4gSyntaxKind::__LAST as u16).map(L4gSyntaxKind::from)
}

#[test]
fn every_node_kind_appears_in_a_snapshot() {
    let ok = snapshots("ok");
    let err = snapshots("err");
    let mut missing = Vec::new();
    for kind in node_kinds() {
        if NEVER_BUILT.contains(&kind) {
            continue;
        }
        // The CST dump prints a node as `KIND@start..end`. Bogus nodes only exist in error recovery: they belong in
        // an `err` snapshot.
        let name = format!("{kind:?}@");
        let found = if name.contains("BOGUS") {
            err.contains(&name)
        } else {
            ok.contains(&name)
        };
        if !found {
            missing.push(name);
        }
    }
    assert!(
        missing.is_empty(),
        "node kinds with no fixture (add a minimal ok or err fixture): {missing:#?}"
    );
}

/// The folders (constructs) under `ok/` and `err/` are the same set.
#[test]
fn ok_and_err_folders_mirror() {
    let folders = |side: &str| -> BTreeSet<String> {
        fs::read_dir(suite(side))
            .expect("readable folder")
            .flatten()
            .filter(|entry| entry.path().is_dir())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect()
    };
    assert_eq!(folders("ok"), folders("err"));
}

/// Every fixture is named in snake_case and holds one case: a fixture with a blank line is two cases in one file.
#[test]
fn fixtures_are_snake_case_and_have_no_blank_lines() {
    let paths = [files(&suite("ok"), "src"), files(&suite("err"), "src")].concat();
    assert!(!paths.is_empty(), "no fixtures");
    for path in paths {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        assert!(
            name.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
            "{} is not snake_case",
            path.display()
        );
        let bytes = fs::read(&path).expect("readable fixture");
        let text = String::from_utf8_lossy(&bytes);
        assert!(
            !text.contains("\n\n"),
            "{} holds more than one case (blank line)",
            path.display()
        );
    }
}

/// Every fixture has a snapshot and every snapshot has a fixture: a missing snapshot is a test that was never accepted,
/// and a stale one belongs to a deleted fixture.
#[test]
fn every_fixture_has_a_snapshot() {
    for side in ["ok", "err"] {
        let sources: BTreeSet<_> = files(&suite(side), "src").into_iter().collect();
        let snapshots: BTreeSet<_> = files(&suite(side), "src.snap")
            .into_iter()
            .map(|path| path.with_extension(""))
            .collect();
        assert_eq!(
            sources, snapshots,
            "fixtures and snapshots differ under {side}"
        );
    }
}
