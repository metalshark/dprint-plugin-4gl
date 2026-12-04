//! `write-dprint-fixtures`: turns the formatter specs that use the default options into two folders for a
//! dprint run: `input` (each spec input) and `expected` (the output block of its snapshot). The CI step
//! runs the built `plugin.wasm` over `input` and requires the result to equal `expected`, then
//! requires `dprint check` on `expected` to pass. Specs whose input has CR line endings, or parse errors
//! (dprint reports an error for those), are left out.

use dprint_plugin_4gl::{Configuration, format_text};

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// The formatter specs the fixtures are made from.
const SPECS: &str = "crates/biome_l4g_formatter/tests/specs/l4g";

/// Reads `--out`; any other argument is an error.
fn parse(args: &[String]) -> Result<PathBuf, String> {
    let mut out = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg != "--out" {
            return Err(format!("unexpected argument `{arg}`"));
        }
        let value = iter
            .next()
            .ok_or_else(|| format!("option `{arg}` needs a value"))?;
        out = Some(PathBuf::from(value));
    }
    out.ok_or_else(|| "write-dprint-fixtures needs --out <dir>".to_string())
}

/// The `.src` files under `dir`, sorted.
fn spec_inputs(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    let mut paths = Vec::new();
    for entry in entries {
        paths.push(
            entry
                .map_err(|e| format!("cannot read {}: {e}", dir.display()))?
                .path(),
        );
    }
    paths.sort();
    for path in paths {
        if path.is_dir() {
            spec_inputs(&path, out)?;
        } else if path.extension().is_some_and(|extension| extension == "src") {
            out.push(path);
        }
    }
    Ok(())
}

/// The output block of a formatter snapshot.
fn snapshot_output(snapshot: &str) -> Option<&str> {
    const MARKER: &str = "\n# Output\n\n-----\n";
    const OPTIONS_END: &str = "-----\n\n```src\n";
    let rest = &snapshot[snapshot.rfind(MARKER)? + MARKER.len()..];
    let output = &rest[rest.find(OPTIONS_END)? + OPTIONS_END.len()..];
    output.strip_suffix("\n```\n")
}

/// Reads a file; `None` when it is absent or not UTF-8, which the caller counts as a spec left out. Any other
/// read error is reported with the path.
fn read_optional(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::InvalidData) => Ok(None),
        Err(e) => Err(format!("cannot read {}: {e}", path.display())),
    }
}

/// Returns `Ok(false)` when no fixture was written.
pub(crate) fn write_fixtures(args: &[String]) -> Result<bool, String> {
    let out = parse(args)?;
    let specs = PathBuf::from(SPECS);
    let mut files = Vec::new();
    spec_inputs(&specs, &mut files)?;

    let config = Configuration::default();
    let (mut written, mut skipped) = (0_usize, 0_usize);
    for file in files {
        let relative = file.strip_prefix(&specs).unwrap_or(&file);
        let snapshot_path = PathBuf::from(format!("{}.snap", file.display()));
        let (Some(input), Some(snapshot)) = (read_optional(&file)?, read_optional(&snapshot_path)?)
        else {
            skipped += 1;
            continue;
        };
        let has_options = file
            .parent()
            .is_some_and(|dir| dir.join("options.json").exists());
        // Only specs that use the default options, which is what a `dprint.json` with no keys gives.
        let usable = !has_options
            && !input.contains('\r')
            && !snapshot.contains("\\r")
            && format_text(&input, &config, &|| false).is_ok();
        let Some(expected) = snapshot_output(&snapshot).filter(|_| usable) else {
            skipped += 1;
            continue;
        };
        for (folder, text) in [("input", input.as_str()), ("expected", expected)] {
            let target = out.join(folder).join(relative);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
            }
            fs::write(&target, text)
                .map_err(|e| format!("cannot write {}: {e}", target.display()))?;
        }
        written += 1;
    }
    println!(
        "write-dprint-fixtures: {written} fixtures written to {}, {skipped} specs left out",
        out.display()
    );
    if written == 0 {
        eprintln!(
            "write-dprint-fixtures: no fixture written; is the working directory the repository root?"
        );
        return Ok(false);
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::snapshot_output;

    #[test]
    fn reads_the_output_block() {
        let snapshot = "---\nsource: x\n---\n# Input\n\n```src\na\n```\n\n# Output\n\n-----\nIndent style: Space\n-----\n\n```src\nA\n```\n";
        assert_eq!(snapshot_output(snapshot), Some("A"));
    }

    #[test]
    fn no_output_block_is_none() {
        assert_eq!(snapshot_output("nothing"), None);
    }
}
