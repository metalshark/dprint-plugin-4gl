//! The properties every parse of every input must have. Shared by the spec harness, the property tests, the depth tests and the corpus tests.

use biome_l4g_parser::{L4gParse, parse_l4g};
use biome_l4g_syntax::L4gSyntaxKind;
use biome_rowan::{Direction, SyntaxKind, TextSize};

/// Checks the invariants and returns the parse. `what` names the input in a failure message.
///
/// - The tree text equals the source (lossless).
/// - The tokens tile the source: each starts where the previous one ends, the first at 0, the last ends at the end.
/// - The last token is `EOF`.
/// - No trailing trivia holds a line end: a line end is a token or leading trivia.
/// - Every diagnostic range lies inside the source, and the diagnostics are in source order.
/// - A tree with a bogus node has at least one diagnostic.
pub fn check(source: &str, what: &dyn Fn() -> String) -> L4gParse {
    let parsed = parse_l4g(source);
    let root = parsed.syntax();
    assert_eq!(
        root.text_with_trivia().to_string(),
        source,
        "not lossless: {}",
        what()
    );

    let mut end = TextSize::from(0);
    let mut last = None;
    for token in root.descendants_tokens(Direction::Next) {
        let range = token.text_range();
        assert_eq!(
            range.start(),
            end,
            "a gap or an overlap before a token: {}",
            what()
        );
        end = range.end();
        for piece in token.trailing_trivia().pieces() {
            assert!(
                !piece.is_newline(),
                "a line end in trailing trivia: {}",
                what()
            );
        }
        last = Some(token.kind());
    }
    assert_eq!(
        usize::from(end),
        source.len(),
        "the tokens do not reach the end: {}",
        what()
    );
    assert_eq!(
        last,
        Some(L4gSyntaxKind::EOF),
        "the last token is not EOF: {}",
        what()
    );

    let mut previous = TextSize::from(0);
    for diagnostic in parsed.diagnostics() {
        if let Some(span) = diagnostic.span() {
            assert!(
                usize::from(span.end()) <= source.len(),
                "a diagnostic range outside the source: {}",
                what()
            );
            assert!(
                span.start() >= previous,
                "the diagnostics are not in source order: {}",
                what()
            );
            previous = span.start();
        }
    }
    if root.descendants().any(|node| node.kind().is_bogus()) {
        assert!(
            !parsed.diagnostics().is_empty(),
            "a bogus node without a diagnostic: {}",
            what()
        );
    }
    parsed
}
