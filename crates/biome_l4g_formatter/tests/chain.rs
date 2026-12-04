//! A chain of binary operators is a left nested tree as deep as the chain is long, and the formatter recurses over it.
//! The parser bounds a chain (`MAX_OPERATOR_CHAIN`, 200 operators), and a chain over the bound is one bogus expression
//! that is kept as written. These tests format both on a small stack, with the deepest block nesting the parser reads
//! open around the chain, so a chain that fits the bound can never overflow.

use biome_l4g_formatter::{L4gFormatOptions, format};
use biome_l4g_parser::parse_l4g;

/// The longest chain the parser reads.
const LIMIT: usize = 200;
/// The deepest nesting of blocks the parser reads, less the block that holds the statement.
const BLOCKS: usize = 199;
/// A release build runs on the 512 KB a plugin gets from a small host thread; a debug build has far larger frames.
const STACK: usize = if cfg!(debug_assertions) {
    32 * 1024 * 1024
} else {
    512 * 1024
};

/// Parses and formats `source` on a thread with a small stack, returning the diagnostic count and the output.
fn format_on_small_stack(source: String) -> (usize, String) {
    std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(move || {
            let parse = parse_l4g(&source);
            let out = format(L4gFormatOptions::default(), &parse.syntax())
                .expect("the formatter does not fail");
            (parse.diagnostics().len(), out)
        })
        .expect("the thread starts")
        .join()
        .expect("the formatter must not overflow the stack")
}

fn chain(operator: &str, operators: usize) -> String {
    format!("X = 1{}", format!(" {operator} 1").repeat(operators))
}

fn in_blocks(statement: &str, blocks: usize) -> String {
    format!(
        "{}{statement}\n{}",
        "If 1\n".repeat(blocks),
        "Endif\n".repeat(blocks)
    )
}

#[test]
fn a_chain_at_the_limit_formats_with_the_deepest_blocks_open() {
    for operator in ["+", "-", "*", "^", "<", "<>", "And", "Or"] {
        let source = in_blocks(&chain(operator, LIMIT), BLOCKS);
        let (diagnostics, out) = format_on_small_stack(source);
        assert_eq!(diagnostics, 0, "{operator}");
        assert_eq!(
            out.matches(&format!(" {operator} 1")).count(),
            LIMIT,
            "{operator}: the operators are kept"
        );
    }
}

#[test]
fn a_chain_at_the_limit_formats_the_same_twice() {
    let (_, once) = format_on_small_stack(in_blocks(&chain("+", LIMIT), 3));
    let (diagnostics, twice) = format_on_small_stack(once.clone());
    assert_eq!(diagnostics, 0);
    assert_eq!(once, twice);
}

#[test]
fn a_chain_over_the_limit_is_kept_as_written_without_overflowing() {
    for operator in ["+", "And", "="] {
        let statement = chain(operator, 50_000);
        let source = in_blocks(&statement, BLOCKS);
        let (diagnostics, out) = format_on_small_stack(source);
        assert_eq!(diagnostics, 1, "{operator}");
        assert!(out.contains(&statement), "{operator}: kept as written");
    }
}

#[test]
fn many_chains_of_the_limit_in_one_file() {
    let source = format!("{}\n", chain("+", LIMIT)).repeat(400);
    let (diagnostics, out) = format_on_small_stack(source);
    assert_eq!(diagnostics, 0);
    assert_eq!(out.matches("X = 1").count(), 400);
    assert_eq!(out.matches(" + 1").count(), 400 * LIMIT);
}

#[test]
fn a_comment_after_a_chain_at_the_limit_stays_on_its_line() {
    let source = format!("{}  # the end\n", chain("+", LIMIT));
    let (diagnostics, out) = format_on_small_stack(source);
    assert_eq!(diagnostics, 0);
    assert!(out.trim_end().ends_with("# the end"), "{out}");
}
