//! Every short string of words, marks and line ends is formatted as if the file had no errors, which is how
//! `formatWithErrors` reaches the layout with a tree that has bogus nodes. None may panic. An input that parses
//! without diagnostics, which is the path every formatted file takes, must also format stably, parse without
//! diagnostics again and keep its tokens and comments.

#[path = "../../biome_l4g_parser/tests/support/mod.rs"]
mod support;
#[path = "common/tree.rs"]
mod tree;

use biome_l4g_formatter::{L4gFormatOptions, format};
use biome_l4g_parser::parse_l4g;

const ALPHABET: [&str; 16] = [
    "If", "Endif", "Mask", "(", ")", ",", "A", ":", "\n", "&", "#c\n", "#", "#<x\n", "'s'", "=",
    "[F]",
];
/// Longest input in words. A debug build sweeps a shorter length than a release build, which is how CI runs it.
const MAX_LEN: u32 = if cfg!(debug_assertions) { 5 } else { 6 };

fn format_forced(text: &str) -> String {
    let parse = parse_l4g(text);
    format(L4gFormatOptions::default(), &parse.syntax()).expect("the formatter does not fail")
}

/// Panics, naming the input, when a check fails. Inputs with parse diagnostics only need to format without a panic.
fn check(text: &str) {
    let once = format_forced(text);
    let before = parse_l4g(text);
    if before.has_errors() {
        return;
    }
    assert_eq!(once, format_forced(&once), "not stable for {text:?}");
    let after = parse_l4g(&once);
    assert!(!after.has_errors(), "output does not parse for {text:?}");
    let options = L4gFormatOptions::default();
    assert_eq!(
        tree::tree_key(&before.syntax(), &options),
        tree::tree_key(&after.syntax(), &options),
        "formatting changed the tree for {text:?}"
    );
}

#[test]
fn every_short_string_formats_stably_and_keeps_clean_input_clean() {
    if std::env::var_os("L4G_SWEEP_ALL").is_none() {
        support::sweep(&ALPHABET, MAX_LEN, "", " ", check);
        return;
    }
    // Opt-in: keep going after a failure and list every input that fails.
    let failing = std::sync::Mutex::new(Vec::new());
    support::sweep(&ALPHABET, MAX_LEN, "", " ", |text| {
        if std::panic::catch_unwind(|| check(text)).is_err() {
            failing.lock().expect("lock").push(text.to_string());
        }
    });
    let mut failing = failing.into_inner().expect("lock");
    failing.sort();
    assert!(failing.is_empty(), "failing inputs: {failing:#?}");
}
