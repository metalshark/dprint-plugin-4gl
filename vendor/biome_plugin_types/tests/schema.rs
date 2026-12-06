//! Keeps the committed JSON Schema files in `schema/` equal to the types.
//!
//! Plugin authors in other languages and repositories read these files, so
//! they are committed rather than generated on demand. When a type changes,
//! this test rewrites the file and fails; review the diff and commit it.

use std::fs;
use std::path::PathBuf;

use biome_plugin_types::{Analysis, ConfigIssue, LintInfo, LintInfoRequest, LintRequest};
use schemars::{JsonSchema, schema_for};

fn check<T: JsonSchema>(file_name: &str, stale: &mut Vec<String>) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("schema")
        .join(file_name);
    let mut expected = serde_json::to_string_pretty(&schema_for!(T)).unwrap();
    expected.push('\n');
    let actual = fs::read_to_string(&path).unwrap_or_default();
    if actual != expected {
        fs::write(&path, expected).unwrap();
        stale.push(file_name.to_string());
    }
}

#[test]
fn committed_schemas_match_the_types() {
    let mut stale = Vec::new();
    check::<LintInfoRequest>("lint_info_request.json", &mut stale);
    check::<LintInfo>("lint_info.json", &mut stale);
    check::<LintRequest>("lint_request.json", &mut stale);
    check::<Analysis>("analysis.json", &mut stale);
    check::<Vec<ConfigIssue>>("config_issues.json", &mut stale);
    assert!(
        stale.is_empty(),
        "rewrote stale schema files, review and commit them: {stale:?}"
    );
}
