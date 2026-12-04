//! Properties of the parser over generated and hostile input: every parse of every input stays lossless and keeps the
//! tree invariants without a panic, no diagnostic is dropped, and the continuation trivia piece is recognised.
//!
//! The sweeps are brute force: every string of up to five characters of a small alphabet (also behind a byte order
//! mark), every string of up to six words of a keyword alphabet, and every keyword and statement verb beside every kind
//! of junk in every statement position.

mod invariants;
mod support;

use biome_l4g_parser::parse_l4g;
use biome_l4g_syntax::{L4gSyntaxKind, L4gTriviaPieceExt};

/// Parses `source` under the invariants (lossless among them); `what` names it in a failure message.
fn check(source: &str) {
    invariants::check(source, &|| format!("{source:?}"));
}

/// The number of diagnostics of `source`, after the parse invariants have held.
fn parse(source: &str) -> usize {
    let what = || source.chars().take(80).collect::<String>();
    invariants::check(source, &what).diagnostics().len()
}

/// One of each kind of character the lexer treats specially.
const ALPHABET: [&str; 16] = [
    "A", " ", "\t", "\r", "\n", "&", "#", "\"", "'", "[", "]", ":", "$", "=", "+", "\u{e9}",
];
const MAX_LEN: u32 = 5;

#[test]
fn every_short_string_is_lossless() {
    support::sweep(&ALPHABET, MAX_LEN, "", "", check);
    support::sweep(&ALPHABET, MAX_LEN, "\u{feff}", "", check);
}

/// Words and marks that drive the keyword rules: `If`, `End`, `Endif`, `Mask`, brackets, a separator, a name, a colon
/// and a line end. A blank after each keeps adjacent words from joining into one name.
const KEYWORD_ALPHABET: [&str; 10] = ["If", "End", "Endif", "Mask", "(", ")", ",", "A", ":", "\n"];
const KEYWORD_MAX_LEN: u32 = 6;

#[test]
fn every_short_keyword_string_is_lossless() {
    support::sweep(&KEYWORD_ALPHABET, KEYWORD_MAX_LEN, "", " ", check);
}

/// Statement verbs that parse as commands, a sample of the word table.
const VERBS: &[&str] = &[
    "append", "assign", "break", "close", "openo", "writeb", "wrseq",
];

/// Every keyword of the grammar (read from the generated kinds, wherever they sit) and the sample of statement verbs.
fn words() -> Vec<&'static str> {
    let keywords: Vec<&'static str> = (0..L4gSyntaxKind::__LAST as u16)
        .filter_map(|raw| L4gSyntaxKind::from(raw).to_string())
        .filter(|text| text.chars().all(|c| c.is_ascii_alphabetic()))
        .collect();
    assert!(!keywords.is_empty(), "the kinds hold no keyword");
    keywords.into_iter().chain(VERBS.iter().copied()).collect()
}

const JUNK: &[&str] = &[
    "@", "?", "1", "\"a\"", "]", ")", "(", "[", "=", ",", "\0", "\u{1}", "\u{7f}", "\u{e9}",
    "\u{65e5}", "::", "->", ".", "..", "\\", "`", "{", "}", "|", "^", "%", "~", "!", "<", ">", "'",
    "$", "#c", "\u{2028}", "\u{a0}", "X", "X,", "X=", "X(", "[A]", "[F:A]", "FF", "&", "A B", "+",
    "*",
];

/// Statement shapes around the pair `{k}` (keyword) and `{j}` (junk).
const TEMPLATES: &[&str] = &[
    "{k} {j}\n",
    "Local {k} {j}\n",
    "A {k} {j}\n",
    "A, {k} {j}\n",
    "If 1 Then\n{k} {j}\nEndif\n",
    "{k} {j}",
    "Funprog F\n{k} {j}\nEnd\n",
    "{j} {k}\n",
    "A = {k} {j}\n",
    "Call X({k} {j})\n",
    "Call {k} {j}\n",
    "Case A\nWhen {k} {j}\nEndcase\n",
    "For I = {k} {j}\n",
    "{k}{j}\n",
];

#[test]
fn every_keyword_with_junk_is_lossless() {
    let words = words();
    for template in TEMPLATES {
        for word in &words {
            for junk in JUNK {
                check(&template.replace("{k}", word).replace("{j}", junk));
            }
        }
    }
}

#[test]
fn a_line_of_junk_is_one_diagnostic() {
    assert_eq!(parse(&"@".repeat(50_000)), 1);
    assert_eq!(parse(&"[".repeat(50_000)), 1);
    assert_eq!(parse(&format!("{}]", "[".repeat(50_000))), 1);
}

#[test]
fn every_diagnostic_is_returned_in_source_order() {
    // The parser never drops a diagnostic: the host decides how many to show. One stray word each, on one line and
    // on many.
    assert_eq!(parse(&"Endif ".repeat(20_000)), 20_000);
    assert_eq!(parse(&"Endif\n".repeat(20_000)), 20_000);
    let source = "Endif ) Endif ] Endif\n".repeat(1_000);
    let parsed = invariants::check(&source, &|| "stray words".to_string());
    let starts: Vec<_> = parsed
        .diagnostics()
        .iter()
        .filter_map(|diagnostic| diagnostic.span().map(|span| span.start()))
        .collect();
    assert!(starts.len() >= 3_000, "{} diagnostics", starts.len());
    assert!(
        starts.windows(2).all(|pair| pair[0] <= pair[1]),
        "out of source order"
    );
}

#[test]
fn many_unclosed_brackets_on_many_lines() {
    assert_eq!(parse(&"X = [A\n".repeat(20_000)), 20_000);
    assert_eq!(parse(&"[\n".repeat(20_000)), 20_000);
}

#[test]
fn a_long_one_line_if_with_many_separators_is_scanned_once() {
    // `If c Then a : b : ... : Endif` looks for the `Endif` after every `:`; the scan is remembered.
    let body = "A = 1 : ".repeat(30_000);
    assert_eq!(parse(&format!("If 1 Then {body}Endif")), 0);
    assert_eq!(parse(&format!("If 1 Then {body}")), 0);
}

#[test]
fn a_half_typed_mask_line_is_one_diagnostic() {
    for source in [
        "Mask 5\n",
        "Mask \"x\"\n",
        "Mask +\n",
        "Mask (A)\n",
        "Mask )\n",
        "Mask .\n",
        "Mask As\n",
        "Local Mask To\n",
        "Mask ~\n",
        "Default Mask 5\n",
        "Local Mask A 5\n",
    ] {
        assert_eq!(parse(source), 1, "{source:?}");
    }
}

#[test]
fn multi_byte_characters_never_split_a_slice() {
    // Diagnostics, their cap and their messages slice the text by byte offset. A one, two, three and four byte
    // character at every character position of statements that make diagnostics, and every cut-off of each, must parse
    // without a panic and keep the tree lossless.
    let templates = [
        "X = ( 1 + ) ",
        "A = 'text' )",
        "[F]X = [",
        "If 1 Then A = 1 : Endif Endif Endif",
        "Call $L From ",
        "Local Char A(10), B",
        "Read [F]X = Endif Endif",
        "# comment\nGoto\n",
        "For I = 1 To\nNext",
        "Case 1\nWhen\nEndcase",
        "X = func A.B(1,",
        "Mask M ; [",
    ];
    let characters = [
        "\u{e9}",
        "\u{20ac}",
        "\u{1f600}",
        "\u{feff}",
        "\u{a0}",
        "\u{2028}",
    ];
    for template in templates {
        let boundaries: Vec<usize> = template
            .char_indices()
            .map(|(offset, _)| offset)
            .chain([template.len()])
            .collect();
        for character in characters {
            for &at in &boundaries {
                let mut source = template.to_string();
                source.insert_str(at, character);
                for cut in source
                    .char_indices()
                    .map(|(offset, _)| offset)
                    .chain([source.len()])
                {
                    parse(&source[..cut]);
                }
            }
        }
    }
}

#[test]
fn the_parse_result_converts_to_a_send_parse_for_any_input() {
    // `From<L4gParse> for AnyParse` unwraps `as_send()`, which holds because the parser always returns a root.
    for source in [
        "",
        "\n",
        "\u{feff}",
        "@",
        "Endif",
        "X = (",
        "If 1\n",
        "\u{1f600}",
        "# only a comment",
    ] {
        let any: biome_parser::AnyParse = parse_l4g(source).into();
        assert_eq!(
            any.syntax::<biome_l4g_syntax::L4gLanguage>().kind(),
            L4gSyntaxKind::L4G_ROOT
        );
    }
}

/// The `&` that continues a statement is a whitespace trivia piece that `is_continuation` recognises.
#[test]
fn the_continuation_is_found_among_the_trivia() {
    let source = "A = 1 + &\n  2\nB = 1\n  & + 2\nC = 1 & 2\n";
    let parsed = parse_l4g(source);
    assert!(parsed.diagnostics().is_empty());
    let mut found = 0;
    for token in parsed
        .syntax()
        .descendants_tokens(biome_rowan::Direction::Next)
    {
        for piece in token
            .leading_trivia()
            .pieces()
            .chain(token.trailing_trivia().pieces())
        {
            if piece.is_continuation() {
                assert_eq!(piece.text(), "&");
                found += 1;
            }
        }
    }
    // The logical and in `C = 1 & 2` is a token, not a continuation.
    assert_eq!(found, 2);
}
