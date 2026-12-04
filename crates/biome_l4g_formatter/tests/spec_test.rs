#![allow(dead_code)] // also built as its own test target, as in Biome

//! Snapshot tests: each `.src` file under `tests/specs/l4g` is formatted with the options of the `options.json`
//! next to it (if any). Every case also checks the guarantees: formatting is idempotent, keeps the tree apart from
//! trivia, case and statement separators, and the output parses as cleanly as the input. Outside `bogus/` an input
//! must parse without diagnostics, so a spec that gains an error cannot quietly become "output equals input".

#[path = "common/guarantees.rs"]
mod guarantees;

use biome_l4g_formatter::{
    ClassCase, FunctionCase, IdentifierCase, IndentStyle, IndentWidth, KeywordCase,
    L4gFormatOptions, L4gIgnoreComments, LineEnding, LineWidth, TrailingNewline,
};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

/// See the parser suite: relative paths from `tests_macros`, resolved at run time.
fn resolve(path: &str) -> PathBuf {
    let p = Path::new(path);
    if p.is_absolute() {
        return p.to_path_buf();
    }
    PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR")
            .expect("CARGO_MANIFEST_DIR set when running cargo tests"),
    )
    .join(p)
}

/// The value of a string option, read through the `FromStr` of its type. Panics on a value that type does not know.
fn parse_str<T: FromStr>(key: &str, value: &Value) -> T
where
    T::Err: std::fmt::Display,
{
    let text = value
        .as_str()
        .unwrap_or_else(|| panic!("options.json: {key} must be a string"));
    text.parse()
        .unwrap_or_else(|e| panic!("options.json: {key} is {text:?}: {e}"))
}

fn parse_bool(key: &str, value: &Value) -> bool {
    value
        .as_bool()
        .unwrap_or_else(|| panic!("options.json: {key} must be true or false"))
}

fn parse_number<T: TryFrom<u64>>(key: &str, value: &Value) -> T {
    value
        .as_u64()
        .and_then(|n| T::try_from(n).ok())
        .unwrap_or_else(|| panic!("options.json: {key} must be a number in range, not {value}"))
}

/// The options named by the `options.json` in `dir`, if there is one, and whether to format a file with parse
/// errors (`formatWithErrors`, the host's decision, which a host keeps outside the formatter options). Panics on a
/// key or a value it does not know, so a misspelt option cannot pass with the defaults.
fn options_from(dir: &Path) -> (L4gFormatOptions, bool) {
    let mut options = L4gFormatOptions::default();
    let mut format_with_errors = false;
    let Ok(text) = fs::read_to_string(dir.join("options.json")) else {
        return (options, format_with_errors);
    };
    let json: Value = serde_json::from_str(&text).expect("options.json is JSON");
    let entries = json.as_object().expect("options.json is an object");
    for (key, value) in entries {
        match key.as_str() {
            "indentStyle" => options.indent_style = parse_str::<IndentStyle>(key, value),
            "indentWidth" => {
                options.indent_width = IndentWidth::try_from(parse_number::<u8>(key, value))
                    .unwrap_or_else(|e| panic!("options.json: indentWidth: {e}"));
            }
            "lineWidth" => {
                options.line_width = LineWidth::try_from(parse_number::<u16>(key, value))
                    .unwrap_or_else(|e| panic!("options.json: lineWidth: {e}"));
            }
            "lineEnding" => options.line_ending = parse_str::<LineEnding>(key, value),
            // The ignore-comment convention of the host: Biome's (the default) or dprint's.
            "ignoreComments" => {
                options.ignore_comments = match value.as_str() {
                    Some("biome") => L4gIgnoreComments::Biome,
                    Some("dprint") => L4gIgnoreComments::dprint(),
                    _ => panic!("options.json: ignoreComments must be \"biome\" or \"dprint\""),
                };
            }
            "keywordCase" => options.keyword_case = parse_str::<KeywordCase>(key, value),
            "functionCase" => options.function_case = parse_str::<FunctionCase>(key, value),
            "identifierCase" => options.identifier_case = parse_str::<IdentifierCase>(key, value),
            "classCase" => options.class_case = parse_str::<ClassCase>(key, value),
            "maxBlankLines" => options.max_blank_lines = parse_number(key, value),
            "formatWithErrors" => format_with_errors = parse_bool(key, value),
            "alignDeclarations" => options.align_declarations = parse_bool(key, value),
            "splitDeclarations" => options.split_declarations = parse_bool(key, value),
            "trailingNewline" => {
                options.trailing_newline = TrailingNewline::from(parse_bool(key, value));
            }
            _ => panic!("options.json: unknown option {key:?}"),
        }
    }
    (options, format_with_errors)
}

/// Whether the spec is under `bogus/`, the folder of inputs that parse with errors.
fn is_bogus(path: &Path) -> bool {
    let specs = resolve("tests/specs/l4g");
    path.strip_prefix(specs)
        .is_ok_and(|rest| rest.components().any(|c| c.as_os_str() == "bogus"))
}

pub fn run(spec_input_file: &str, _expected_file: &str, test_directory: &str, _file_type: &str) {
    let path = resolve(spec_input_file);
    let test_directory = resolve(test_directory);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .expect("file name");
    let input = fs::read_to_string(&path).expect("readable spec file");
    let (options, format_with_errors) = options_from(path.parent().expect("parent directory"));
    if !is_bogus(&path) {
        let parse = biome_l4g_parser::parse_l4g(&input);
        assert!(
            !parse.has_errors(),
            "{file_name} has parse errors; only specs under bogus/ may"
        );
    }

    let output = guarantees::check_guarantees(&options, format_with_errors, &input, file_name);

    let shown = |s: &str| s.replace('\r', "\\r");
    let snapshot = format!(
        "# Input\n\n```src\n{}\n```\n\n# Output\n\n-----\n{options}Format with errors: {format_with_errors}\n-----\n\n```src\n{}\n```\n",
        shown(&input),
        shown(&output)
    );
    insta::with_settings!({
        prepend_module_to_snapshot => false,
        snapshot_path => &test_directory,
    }, {
        insta::assert_snapshot!(file_name, snapshot);
    });
}
