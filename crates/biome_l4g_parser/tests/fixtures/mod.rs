//! The file walker shared by the parser test targets that read fixture or corpus folders.
//! Each `tests/*.rs` file is its own target, so a target that needs it declares `mod fixtures;`.

use std::fs;
use std::path::{Path, PathBuf};

/// Every file under `dir`, at any depth, whose name ends in `.{extension}`, sorted. Panics when a folder cannot be
/// read, so a missing corpus or suite cannot pass as an empty one.
pub fn files(dir: &Path, extension: &str) -> Vec<PathBuf> {
    fn walk(dir: &Path, suffix: &str, out: &mut Vec<PathBuf>) {
        let entries = fs::read_dir(dir)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", dir.display()));
        for path in entries.flatten().map(|entry| entry.path()) {
            if path.is_dir() {
                walk(&path, suffix, out);
            } else if path.to_string_lossy().ends_with(suffix) {
                out.push(path);
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, &format!(".{extension}"), &mut out);
    out.sort();
    out
}
