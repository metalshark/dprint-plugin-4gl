#![cfg(test)]

use super::L4gLexer;
use biome_l4g_syntax::L4gSyntaxKind::{self, *};
use biome_parser::lexer::{Lexer, LexerWithCheckpoint};
use biome_rowan::SyntaxKind;

/// Lexes `src` and returns every token (trivia included) with its text.
/// Asserts that the tokens rebuild the source text exactly.
fn lex(src: &str) -> Vec<(L4gSyntaxKind, String)> {
    let mut lexer = L4gLexer::from_str(src);
    let mut tokens = vec![];
    while lexer.next_token(()) != EOF {
        tokens.push((lexer.current(), src[lexer.current_range()].to_string()));
    }
    let rebuilt: String = tokens.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(rebuilt, src, "the tokens must be lossless");
    tokens
}

fn kinds(src: &str) -> Vec<L4gSyntaxKind> {
    lex(src).into_iter().map(|(kind, _)| kind).collect()
}

#[test]
fn names_and_dollar_suffix() {
    assert_eq!(kinds("abc left$ date$ Date"), [
        IDENT, WHITESPACE, IDENT, WHITESPACE, IDENT, WHITESPACE, DATE_KW
    ]);
}

#[test]
fn unterminated_string_ends_at_the_line_end() {
    assert_eq!(kinds("\"abc\nD"), [L4G_STRING_LITERAL, EOL, IDENT]);
}

#[test]
fn bracket_and_label_tokens() {
    assert_eq!(kinds("[F:ALIAS]FIELD"), [L_BRACK, IDENT, COLON, IDENT, R_BRACK, IDENT]);
    assert_eq!(kinds("[M:MASK]F [S]fstat [L]X"), [
        L_BRACK, IDENT, COLON, IDENT, R_BRACK, IDENT, WHITESPACE, L_BRACK, IDENT, R_BRACK, IDENT,
        WHITESPACE, L_BRACK, IDENT, R_BRACK, IDENT
    ]);
    assert_eq!(kinds("$LABEL"), [L4G_LABEL_LITERAL]);
}

#[test]
fn words_in_brackets_are_never_keywords() {
    assert_eq!(kinds("[Date:First]"), [L_BRACK, IDENT, COLON, IDENT, R_BRACK]);
}

#[test]
fn date_brackets_are_literals() {
    assert_eq!(kinds("[17/05/2019]"), [L4G_DATE_LITERAL]);
    assert_eq!(kinds("[0/0/0] [01/01/00]"), [L4G_DATE_LITERAL, WHITESPACE, L4G_DATE_LITERAL]);
    // Real Sage code writes blanks around the slashes.
    assert_eq!(kinds("[0 / 0 / 0]"), [L4G_DATE_LITERAL]);
    // No time literal: no page and no script writes one.
    assert_ne!(kinds("[12:30:00]"), [L4G_DATE_LITERAL]);
    assert_ne!(kinds("[1/2]"), [L4G_DATE_LITERAL]);
    // A single number or a class text is not a date.
    assert_eq!(kinds("[5]"), [L_BRACK, IDENT, R_BRACK]);
}

#[test]
fn unterminated_bracket_is_one_error_token_to_the_line_end() {
    assert_eq!(kinds("[abc d
E"), [ERROR_TOKEN, EOL, IDENT]);
}

#[test]
fn tilde_equals_and_question() {
    assert_eq!(kinds("A ~= B ? C"), [
        IDENT, WHITESPACE, TILDEEQ, WHITESPACE, IDENT, WHITESPACE, QUESTION, WHITESPACE, IDENT
    ]);
}

#[test]
fn a_comment_after_an_unclosed_bracket_stays_a_comment() {
    assert_eq!(kinds("X = [L A  # keep this note"), [
        IDENT, WHITESPACE, EQ, WHITESPACE, ERROR_TOKEN, COMMENT
    ]);
}

#[test]
fn a_hash_inside_a_closed_bracket_starts_a_comment() {
    // The bracket search stops at `#`, so the `]` after it is part of the comment.
    assert_eq!(kinds("X = [A # x]"), [
        IDENT, WHITESPACE, EQ, WHITESPACE, ERROR_TOKEN, COMMENT
    ]);
    assert_eq!(kinds("[A] # x"), [L_BRACK, IDENT, R_BRACK, WHITESPACE, COMMENT]);
}

#[test]
fn a_blank_line_is_not_a_second_eol() {
    assert_eq!(kinds("A\n\n  \nB\n"), [IDENT, EOL, NEWLINE, WHITESPACE, NEWLINE, IDENT, EOL]);
    assert_eq!(kinds("# only a comment\nA"), [COMMENT, NEWLINE, IDENT]);
}

#[test]
fn operators() {
    assert_eq!(kinds("<> <= >= != < > = + - * / % .."), [
        NEQ, WHITESPACE, LTEQ, WHITESPACE, GTEQ, WHITESPACE, BANGEQ, WHITESPACE, L_ANGLE,
        WHITESPACE, R_ANGLE, WHITESPACE, EQ, WHITESPACE, PLUS, WHITESPACE, MINUS, WHITESPACE,
        STAR, WHITESPACE, SLASH, WHITESPACE, PERCENT, WHITESPACE, DOT2
    ]);
}

#[test]
fn unexpected_character_is_an_error_token() {
    assert_eq!(kinds("A @ B"), [IDENT, WHITESPACE, ERROR_TOKEN, WHITESPACE, IDENT]);
}

#[test]
fn ampersand_is_and_in_the_middle_of_a_line() {
    assert_eq!(kinds("A & B"), [IDENT, WHITESPACE, AMP, WHITESPACE, IDENT]);
    assert_eq!(kinds("(A)& B"), [L_PAREN, IDENT, R_PAREN, AMP, WHITESPACE, IDENT]);
}

#[test]
fn compound_assignment_operators() {
    assert_eq!(kinds("A += 1"), [IDENT, WHITESPACE, PLUSEQ, WHITESPACE, L4G_NUMBER_LITERAL]);
    // Real code writes the blanks (a string append); the spaced form is one token that keeps them.
    assert_eq!(lex("A + = 1")[2], (PLUSEQ, "+ =".to_string()));
    assert_eq!(kinds("A -= *= /="), [
        IDENT, WHITESPACE, MINUSEQ, WHITESPACE, STAREQ, WHITESPACE, SLASHEQ
    ]);
    assert_eq!(kinds("A + B"), [IDENT, WHITESPACE, PLUS, WHITESPACE, IDENT]);
}

#[test]
fn bang_pipe_and_semicolon() {
    assert_eq!(kinds("!A | B ; C"), [
        BANG, IDENT, WHITESPACE, PIPE, WHITESPACE, IDENT, WHITESPACE, SEMICOLON, WHITESPACE, IDENT
    ]);
}

#[test]
fn bom_is_not_part_of_the_first_line() {
    // A comment, and an `&` that continues the first statement, work after a BOM as they do without one.
    assert_eq!(kinds("\u{feff}# c\nA"), [UNICODE_BOM, COMMENT, NEWLINE, IDENT]);
    assert_eq!(kinds("\u{feff}& A"), [UNICODE_BOM, CONTINUATION, WHITESPACE, IDENT]);
    assert_eq!(kinds("# c\nA"), [COMMENT, NEWLINE, IDENT]);
    assert_eq!(kinds("& A"), [CONTINUATION, WHITESPACE, IDENT]);
}

#[test]
fn rewind_restores_the_lexer_state() {
    // Lex to the end, rewind to the checkpoint after every token in turn, and lex the rest again: the tokens and the
    // diagnostics must be the ones of a straight run. The inputs cross a continuation, a bracket and a BOM.
    let sources = [
        "A = 1 + &\n  2\nB = [F:ALIAS]FIELD\nC = 3",
        "A = 1\n  & + 2\n[X:Y]Z = \"open\n# c\nD",
        "\u{feff}# comment\nA = [OPEN\nB @ C\n& D",
        "If A & B\n  C = [17/05/2019]\nEndif",
    ];
    for src in sources {
        let mut straight = L4gLexer::from_str(src);
        let mut tokens = vec![];
        let mut checkpoints = vec![];
        loop {
            let kind = straight.next_token(());
            tokens.push((kind, straight.current_range()));
            checkpoints.push(straight.checkpoint());
            if kind == EOF {
                break;
            }
        }
        let diagnostics = straight.finish().len();
        checkpoints.pop(); // after `EOF` there is nothing left to lex
        for (index, checkpoint) in checkpoints.into_iter().enumerate() {
            let mut lexer = L4gLexer::from_str(src);
            while lexer.next_token(()) != EOF {}
            lexer.rewind(checkpoint);
            let mut rest = vec![];
            loop {
                let kind = lexer.next_token(());
                rest.push((kind, lexer.current_range()));
                if kind == EOF {
                    break;
                }
            }
            assert_eq!(rest, tokens[index + 1..], "after token {index} of {src:?}");
            assert_eq!(lexer.finish().len(), diagnostics, "after token {index} of {src:?}");
        }
    }
}

#[test]
fn a_token_after_a_line_end_has_a_preceding_line_break() {
    let mut lexer = L4gLexer::from_str("A\n\n  B & \n C");
    let mut breaks = vec![];
    while lexer.next_token(()) != EOF {
        if !lexer.current().is_trivia() {
            breaks.push((lexer.current(), lexer.has_preceding_line_break()));
        }
    }
    assert_eq!(breaks, [(IDENT, false), (EOL, false), (IDENT, true), (IDENT, true)]);
}

/// The text of every keyword kind, in the generated order.
fn keyword_texts() -> impl Iterator<Item = (&'static str, L4gSyntaxKind)> {
    (L4gSyntaxKind::SUBPROG_KW as u16..=L4gSyntaxKind::EXECSQL_KW as u16).map(|raw| {
        let kind = L4gSyntaxKind::from(raw);
        (kind.to_string().expect("a keyword has text"), kind)
    })
}

#[test]
fn every_keyword_is_found_and_longer_words_are_names() {
    // A keyword is found whatever its length, in any case.
    for (text, kind) in keyword_texts() {
        assert_eq!(kinds(text), [kind], "{text}");
        assert_eq!(kinds(&text.to_ascii_uppercase()), [kind], "{text}");
    }
    // Statement verbs and functions are names to the lexer.
    for word in ["break", "openo", "left$", "contains$"] {
        assert_eq!(kinds(word), [IDENT], "{word}");
    }
    assert_eq!(kinds("subprogxx subprogxxx"), [IDENT, WHITESPACE, IDENT]);
}

#[test]
fn numbers_are_digits_with_an_optional_fraction() {
    assert_eq!(kinds("12 1.5"), [L4G_NUMBER_LITERAL, WHITESPACE, L4G_NUMBER_LITERAL]);
    assert_eq!(kinds("1..3"), [L4G_NUMBER_LITERAL, DOT2, L4G_NUMBER_LITERAL]);
    // A trailing dot belongs to the number; a leading dot and an exponent are not seen in the corpus.
    assert_eq!(kinds("1."), [L4G_NUMBER_LITERAL]);
    assert_eq!(kinds("0.,6"), [L4G_NUMBER_LITERAL, COMMA, L4G_NUMBER_LITERAL]);
    assert_eq!(kinds("1.)"), [L4G_NUMBER_LITERAL, R_PAREN]);
    assert_eq!(kinds("1.mod"), [L4G_NUMBER_LITERAL, DOT, MOD_KW]);
    assert_eq!(kinds(".5"), [DOT, L4G_NUMBER_LITERAL]);
    assert_eq!(kinds("1E5"), [L4G_NUMBER_LITERAL, IDENT]);
    // An open range: `1..` is a number and the range operator.
    assert_eq!(kinds("1.. + 2"), [
        L4G_NUMBER_LITERAL, DOT2, WHITESPACE, PLUS, WHITESPACE, L4G_NUMBER_LITERAL
    ]);
    // Three dots: the number `1.` and the range operator.
    assert_eq!(kinds("1...9"), [L4G_NUMBER_LITERAL, DOT2, L4G_NUMBER_LITERAL]);
}

#[test]
fn a_blank_run_is_spaces_and_tabs_only() {
    let mut lexer = L4gLexer::from_str(" \t \u{b}A");
    assert_eq!(lexer.next_token(()), WHITESPACE);
    assert_eq!(lexer.current_range(), biome_l4g_syntax::TextRange::new(0.into(), 3.into()));
    assert_eq!(lexer.next_token(()), ERROR_TOKEN);
    assert_eq!(lexer.finish().len(), 1, "one diagnostic, from this language, and no CSS one");
}

#[test]
fn a_run_of_unexpected_characters_is_one_token_with_one_diagnostic() {
    assert_eq!(kinds("A @@@ B"), [IDENT, WHITESPACE, ERROR_TOKEN, WHITESPACE, IDENT]);
    assert_eq!(lex("A @@# B")[2], (ERROR_TOKEN, "@@".to_string()));
    assert_eq!(kinds("~~="), [ERROR_TOKEN, TILDEEQ]);
    assert_eq!(kinds("}{ \u{e9}\u{e9}"), [ERROR_TOKEN, WHITESPACE, ERROR_TOKEN]);
    let junk = "@".repeat(1000);
    let mut lexer = L4gLexer::from_str(&junk);
    assert_eq!(lexer.next_token(()), ERROR_TOKEN);
    assert_eq!(lexer.next_token(()), EOF);
    assert_eq!(lexer.finish().len(), 1);
}

// Boundary and byte-level inputs, diagnostic messages and ranges.

/// Lexes `src` and returns the diagnostics as `(message, start, end)`.
fn diagnostics(src: &str) -> Vec<(String, usize, usize)> {
    use biome_diagnostics::{Diagnostic, PrintDescription};
    let mut lexer = L4gLexer::from_str(src);
    while lexer.next_token(()) != EOF {}
    lexer
        .finish()
        .iter()
        .map(|d| {
            let span = d.location().span.expect("a lexer diagnostic has a range");
            (
                PrintDescription(d).to_string(),
                usize::from(span.start()),
                usize::from(span.end()),
            )
        })
        .collect()
}

fn no_diagnostics(src: &str) {
    assert_eq!(diagnostics(src), [], "{src:?}");
}

#[test]
fn empty_input_and_a_missing_final_newline() {
    assert_eq!(kinds(""), []);
    assert_eq!(kinds("A"), [IDENT]);
    assert_eq!(kinds("A\n"), [IDENT, EOL]);
    no_diagnostics("");
}

#[test]
fn an_ampersand_as_the_last_byte_is_a_continuation() {
    assert_eq!(kinds("A &"), [IDENT, WHITESPACE, CONTINUATION]);
    // A blank line after it ends the statement: the line end is a token, and the blank line is trivia.
    assert_eq!(kinds("A &\n\nB"), [IDENT, WHITESPACE, CONTINUATION, NEWLINE, EOL, IDENT]);
    no_diagnostics("A &");
}

#[test]
fn a_continuation_works_with_crlf_a_tab_and_a_comment_line() {
    assert_eq!(kinds("A &\r\nB"), [IDENT, WHITESPACE, CONTINUATION, NEWLINE, IDENT]);
    assert_eq!(lex("A &\r\nB")[3], (NEWLINE, "\r\n".to_string()));
    assert_eq!(kinds("A\t&\nB"), [IDENT, WHITESPACE, CONTINUATION, NEWLINE, IDENT]);
    // After a comment-only line the `&` still continues, as the first character of a line.
    assert_eq!(kinds("# c\n& B"), [COMMENT, NEWLINE, CONTINUATION, WHITESPACE, IDENT]);
}

#[test]
fn a_byte_order_mark_alone_or_before_a_blank_line() {
    assert_eq!(kinds("\u{feff}"), [UNICODE_BOM]);
    assert_eq!(kinds("\u{feff}\n"), [UNICODE_BOM, NEWLINE]);
    assert_eq!(kinds("\u{feff}\nA"), [UNICODE_BOM, NEWLINE, IDENT]);
    no_diagnostics("\u{feff}");
    // Only the first character may be a byte order mark.
    let found = diagnostics("\u{feff}\u{feff}A");
    assert_eq!(found.len(), 1);
    assert!(found[0].0.starts_with("Unexpected character"));
    assert_eq!((found[0].1, found[0].2), (3, 6));
}

#[test]
fn non_ascii_is_free_in_comments_and_strings_and_an_error_in_code() {
    no_diagnostics("# \u{e9}");
    no_diagnostics("\"\u{e9}\"");
    assert_eq!(
        diagnostics("A = \u{e9}"),
        [("Unexpected character `\u{e9}`.".to_string(), 4, 6)]
    );
    // One diagnostic per run, and the range covers the whole multi-byte run.
    assert_eq!(
        diagnostics("A = \u{e9}\u{e9} + \u{e9}"),
        [
            ("Unexpected characters `\u{e9}\u{e9}`.".to_string(), 4, 8),
            ("Unexpected character `\u{e9}`.".to_string(), 11, 13),
        ]
    );
}

#[test]
fn comment_and_continuation_marks_inside_strings_and_brackets() {
    assert_eq!(kinds("\"a # b & c\""), [L4G_STRING_LITERAL]);
    no_diagnostics("\"a # b & c\"");
    // Inside a closed bracket a `&` is an unexpected character.
    let found = diagnostics("[a & c]");
    assert_eq!(found.iter().map(|d| (d.1, d.2)).collect::<Vec<_>>(), [(3, 4)]);
    // A `#` leaves the bracket unclosed: one diagnostic for the bracket, and the rest is a comment.
    let found = diagnostics("[a # b & c]");
    assert_eq!(found.iter().map(|d| (d.1, d.2)).collect::<Vec<_>>(), [(0, 3)]);
}

#[test]
fn unicode_comments_and_strings_stop_at_the_same_line_boundaries() {
    for newline in ["\n", "\r", "\r\n"] {
        for quote in ['\'', '"'] {
            let literal = format!("{quote}é{quote}{quote}🙂{quote}");
            let source = format!("{literal}#猫{newline}X");
            assert_eq!(lex(&source), [
                (L4G_STRING_LITERAL, literal),
                (COMMENT, "#猫".into()),
                (EOL, newline.into()),
                (IDENT, "X".into()),
            ]);
            let broken = format!("{quote}🙂{newline}X");
            assert_eq!(diagnostics(&broken), [("String is missing a closing quote.".into(), 0, 5)]);
        }
    }
}

#[test]
fn quotes_inside_strings() {
    assert_eq!(kinds("\"it's\""), [L4G_STRING_LITERAL]);
    assert_eq!(kinds("'say \"x\"'"), [L4G_STRING_LITERAL]);
    assert_eq!(kinds("\"\"\"\""), [L4G_STRING_LITERAL]);
    no_diagnostics("\"\"\"\"");
    // Three quotes are a doubled quote that is never closed.
    assert_eq!(
        diagnostics("\"\"\""),
        [("String is missing a closing quote.".to_string(), 0, 3)]
    );
}

#[test]
fn an_unterminated_string_at_the_end_of_the_file() {
    assert_eq!(kinds("\"abc"), [L4G_STRING_LITERAL]);
    assert_eq!(
        diagnostics("\"abc"),
        [("String is missing a closing quote.".to_string(), 0, 4)]
    );
    // The string ends at the line end, and the next line lexes as usual.
    assert_eq!(diagnostics("'abc\nB = 1").len(), 1);
}

#[test]
fn brackets_at_the_end_of_the_file_empty_and_with_a_quote() {
    assert_eq!(kinds("["), [ERROR_TOKEN]);
    assert_eq!(
        diagnostics("["),
        [("Bracket is missing a closing `]` on the same line.".to_string(), 0, 1)]
    );
    assert_eq!(kinds("[]"), [L_BRACK, R_BRACK]);
    no_diagnostics("[]");
    // A quote inside a bracket is not a string.
    assert_eq!(kinds("[a\"b]"), [L_BRACK, IDENT, ERROR_TOKEN, IDENT, R_BRACK]);
    assert_eq!(diagnostics("[a\"b]").len(), 1);
}

#[test]
fn a_dollar_is_a_label_only_before_a_name() {
    assert_eq!(kinds("$"), [ERROR_TOKEN]);
    assert_eq!(
        diagnostics("$"),
        [("A label is `$` followed by a name.".to_string(), 0, 1)]
    );
    assert_eq!(kinds("$1"), [ERROR_TOKEN, L4G_NUMBER_LITERAL]);
    assert_eq!(diagnostics("$1").len(), 1);
    // A label has no trailing dollar: the second `$` is a lone one, at its own range.
    assert_eq!(kinds("$LABEL$"), [L4G_LABEL_LITERAL, ERROR_TOKEN]);
    assert_eq!(
        diagnostics("$LABEL$"),
        [("A label is `$` followed by a name.".to_string(), 6, 7)]
    );
    no_diagnostics("$LABEL");
}

#[test]
fn number_forms() {
    assert_eq!(kinds("-1"), [MINUS, L4G_NUMBER_LITERAL]);
    // `1.5.2` is the number `1.5`, a dot and the number `2`.
    assert_eq!(kinds("1.5.2"), [L4G_NUMBER_LITERAL, DOT, L4G_NUMBER_LITERAL]);
}

#[test]
fn a_word_with_a_keyword_prefix_or_suffix_is_a_name() {
    assert_eq!(kinds("Date_1"), [IDENT]);
    assert_eq!(kinds("Dates"), [IDENT]);
    assert_eq!(kinds("date$"), [IDENT]);
    assert_eq!(kinds("Endifx"), [IDENT]);
    assert_eq!(kinds("If1"), [IDENT]);
    assert_eq!(kinds("end_"), [IDENT]);
    assert_eq!(kinds("Date"), [DATE_KW]);
}

#[test]
fn words_of_nine_and_ten_bytes() {
    // The keyword buffer holds eight bytes: longer words are names without a lookup.
    assert_eq!(kinds("abcdefgh abcdefghi abcdefghij"), [
        IDENT, WHITESPACE, IDENT, WHITESPACE, IDENT
    ]);
    assert_eq!(kinds("ENDCASEXY"), [IDENT]);
    assert_eq!(lex("abcdefghij")[0].1, "abcdefghij");
}

#[test]
fn every_keyword_is_found_in_every_case() {
    for (text, kind) in keyword_texts() {
        let upper = text.to_ascii_uppercase();
        let mut mixed = String::new();
        let mut capital = String::new();
        for (index, c) in text.chars().enumerate() {
            mixed.push(if index % 2 == 0 { c.to_ascii_uppercase() } else { c });
            capital.push(if index == 0 { c.to_ascii_uppercase() } else { c });
        }
        for variant in [text.to_string(), upper, mixed, capital] {
            assert_eq!(kinds(&variant), [kind], "{variant}");
        }
    }
}

#[test]
fn comparison_operators_next_to_blanks_and_brackets() {
    assert_eq!(kinds("!="), [BANGEQ]);
    // A blank between the two characters splits them, except for the compound assignments.
    assert_eq!(kinds("! ="), [BANG, WHITESPACE, EQ]);
    assert_eq!(kinds("< ="), [LTEQ]);
    assert_eq!(kinds("<  \t="), [LTEQ]);
    assert_eq!(kinds("< =="), [L_ANGLE, WHITESPACE, EQ, EQ]);
    assert_eq!(kinds("> ="), [R_ANGLE, WHITESPACE, EQ]);
    assert_eq!(kinds("^"), [CARET]);
    assert_eq!(kinds("=="), [EQ, EQ]);
    assert_eq!(kinds("+=="), [PLUS, EQ, EQ]);
    // After a bracket the `-=` is still one compound assignment token.
    assert_eq!(kinds("[X]-="), [L_BRACK, IDENT, R_BRACK, MINUSEQ]);
}

#[test]
fn a_compound_assignment_does_not_span_a_continuation() {
    assert_eq!(kinds("A + &\n ="), [
        IDENT, WHITESPACE, PLUS, WHITESPACE, CONTINUATION, NEWLINE, WHITESPACE, EQ
    ]);
}

#[test]
fn ampersands_in_a_row() {
    // At the start of a line, each `&` continues; in the middle of a line each is a logical and.
    assert_eq!(kinds("&&"), [CONTINUATION, CONTINUATION]);
    assert_eq!(kinds("& &"), [CONTINUATION, WHITESPACE, CONTINUATION]);
    assert_eq!(kinds("A && B"), [IDENT, WHITESPACE, AMP, AMP, WHITESPACE, IDENT]);
    assert_eq!(kinds("A & & B"), [IDENT, WHITESPACE, AMP, WHITESPACE, AMP, WHITESPACE, IDENT]);
}

#[test]
fn a_colon_before_a_comment_at_the_end_of_a_line() {
    assert_eq!(kinds("A : # c"), [IDENT, WHITESPACE, COLON, WHITESPACE, COMMENT]);
    assert_eq!(kinds("A : # c\nB"), [IDENT, WHITESPACE, COLON, WHITESPACE, COMMENT, EOL, IDENT]);
}

#[test]
fn a_crlf_or_a_lone_cr_is_one_line_end() {
    assert_eq!(kinds("A =\r\n"), [IDENT, WHITESPACE, EQ, EOL]);
    assert_eq!(lex("A =\r\n")[3].1, "\r\n");
    assert_eq!(kinds("A\rB"), [IDENT, EOL, IDENT]);
}

#[test]
fn a_vertical_tab_is_an_unexpected_character_with_a_range() {
    assert_eq!(
        diagnostics("A\u{b}"),
        [("Unexpected character `\u{b}`.".to_string(), 1, 2)]
    );
}

#[test]
fn a_very_long_line_lexes_in_one_pass() {
    let line = format!("A = {}", "1 + ".repeat(25_000));
    assert!(line.len() > 100_000);
    let tokens = lex(&line);
    assert_eq!(tokens.len(), 4 + 25_000 * 4);
    no_diagnostics(&line);
}
