//! Helpers shared by the rules.

use biome_l4g_syntax::{L4gRoot, L4gSyntaxKind, L4gSyntaxNode};
use biome_rowan::{AstNode, Direction, TextRange, TextSize};
use camino::Utf8Path;

/// The number of leading bytes of a script that carry the banner of a generated web-service wrapper (a copy of one may
/// have another name).
const GENERATED_BANNER_BYTES: usize = 800;

/// The banner the vendor's web-service generator writes at the top of a wrapper, in lower case.
const GENERATED_BANNER: &str = "publication d'un web-service";

/// A comment in the source, with the line it starts on.
pub(crate) struct CommentText {
    /// The text after the `#`, trimmed.
    pub text: String,
    /// The range of the comment, `#` included.
    pub range: TextRange,
    /// The 1-based line the comment starts on, counting `\n`.
    pub line: usize,
}

/// The comments of the script in source order, read as the iterator advances.
///
/// A comment is trivia: it hangs on the token that follows it (or, on a line with code, the token before it).
/// Suppression comments are left out, and so are their lines in the line count, so that the comments the suppression
/// fix adds change no rule's view of the script.
pub(crate) fn comments(root: &L4gRoot) -> impl Iterator<Item = CommentText> {
    let mut line = 1;
    // After a suppression comment, the line end that closes its line.
    let mut in_suppression = false;
    root.syntax()
        .descendants_tokens(Direction::Next)
        .flat_map(move |token| {
            let mut out = Vec::new();
            let mut visit = |text: &str, range: TextRange, is_comment: bool| {
                if is_comment && is_suppression_comment(text) {
                    in_suppression = true;
                    return;
                }
                let mut breaks = text.bytes().filter(|b| *b == b'\n').count();
                if in_suppression && breaks > 0 {
                    in_suppression = false;
                    breaks -= 1;
                }
                if is_comment {
                    out.push(CommentText {
                        text: text.strip_prefix('#').unwrap_or(text).trim().to_string(),
                        range,
                        line,
                    });
                }
                line += breaks;
            };
            for piece in token.leading_trivia().pieces() {
                visit(piece.text(), piece.text_range(), piece.is_comments());
            }
            visit(token.text_trimmed(), token.text_trimmed_range(), false);
            for piece in token.trailing_trivia().pieces() {
                visit(piece.text(), piece.text_range(), piece.is_comments());
            }
            out
        })
}

/// The text of `node` read as code: its tokens joined by one space, every string literal emptied to `""` and the comments left out.
pub(crate) fn code_text(node: &L4gSyntaxNode) -> String {
    let mut out = String::new();
    for token in node.descendants_tokens(Direction::Next) {
        if !out.is_empty() {
            out.push(' ');
        }
        if token.kind() == L4gSyntaxKind::L4G_STRING_LITERAL {
            out.push_str("\"\"");
        } else {
            out.push_str(token.text_trimmed());
        }
    }
    out
}

/// `true` for a script the platform generates: a file whose name starts with `W`, or one that opens with the
/// web-service generator's banner.
///
/// The platform writes the scripts it generates from the dictionary under names that start with `W`: masks (`W0`, `W1`,
/// …), windows (`WG`), objects (`WO`), classes (`WM`), import and export templates (`WW`), web services (`WJ`), price
/// rules and more. Each carries a generator's banner. A custom script starts with `X`, `Y` or `Z`, so it never matches.
pub fn is_generated(path: &Utf8Path, root: &L4gRoot) -> bool {
    if path
        .file_name()
        .is_some_and(|name| name.get(..1).is_some_and(|p| p.eq_ignore_ascii_case("W")))
    {
        return true;
    }
    for token in root.syntax().descendants_tokens(Direction::Next) {
        if usize::from(token.text_range().start()) >= GENERATED_BANNER_BYTES {
            break;
        }
        for piece in token
            .leading_trivia()
            .pieces()
            .chain(token.trailing_trivia().pieces())
        {
            let start = usize::from(piece.text_range().start());
            if start >= GENERATED_BANNER_BYTES {
                return false;
            }
            if piece.is_comments() {
                let text = piece.text();
                let head = &text[..text.floor_char_boundary(GENERATED_BANNER_BYTES - start)];
                if !is_suppression_comment(head)
                    && head
                        .as_bytes()
                        .windows(GENERATED_BANNER.len())
                        .any(|w| w.eq_ignore_ascii_case(GENERATED_BANNER.as_bytes()))
                {
                    return true;
                }
            }
        }
    }
    false
}

/// Whether a comment (`#` included) is a suppression comment: `# biome-ignore`, `-all`, `-start` or `-end`.
pub(crate) fn is_suppression_comment(text: &str) -> bool {
    text.trim_start()
        .strip_prefix('#')
        .is_some_and(|rest| rest.trim_start().starts_with("biome-ignore"))
}

/// The range a whole-file diagnostic points at: the first line of the script after any suppression comments, from its
/// first character after the indentation to the line end, excluded. A suppression comment goes directly above the line
/// a diagnostic starts on, so the comments the suppression fix adds for these diagnostics stack above that line and do
/// not move it.
pub(crate) fn file_start_range(root: &L4gRoot) -> TextRange {
    // A BOM is its own token. Preserve byte offsets but exclude it from the
    // header and suppression checks. Scan only newly appended bytes.
    let mut text = String::new();
    let mut line_start = 0;
    let mut tokens = root.syntax().descendants_tokens(Direction::Next);
    let line_end = 'line: loop {
        let Some(token) = tokens.next() else {
            break text.len();
        };
        let previous = text.len();
        text.push_str(token.text());
        if token.kind() == L4gSyntaxKind::UNICODE_BOM && previous == 0 {
            line_start = text.len();
        }
        for (offset, _) in text[previous..].match_indices('\n') {
            let end = previous + offset;
            if !is_suppression_comment(&text[line_start..end]) {
                break 'line end;
            }
            line_start = end + 1;
        }
    };
    let line = &text[line_start..line_end];
    let start = line_start + line.len() - line.trim_start_matches([' ', '\t']).len();
    let file_end = root.syntax().text_range_with_trivia().end();
    let size = |length: usize| TextSize::try_from(length).unwrap_or_default().min(file_end);
    TextRange::new(size(start), size(line_end.max(start + 1)))
}

/// Levenshtein distance in characters, capped at three. Both spelling checks
/// accept at most two edits, so only the five diagonals within two of a match
/// matter. Configuration keys ignore ASCII case, variable names are normalized.
pub fn spelling_distance(a: &str, b: &str, ignore_ascii_case: bool) -> usize {
    spelling_distance_or_prefix(a, b, ignore_ascii_case).unwrap_or(3)
}

/// When every alignment of a prefix already costs more than two edits, no
/// extension of that prefix can match. Return it so a sorted search can skip
/// other candidates with the same prefix.
pub(crate) fn spelling_distance_or_prefix<'a>(
    a: &'a str,
    b: &str,
    ignore_ascii_case: bool,
) -> Result<usize, &'a str> {
    const FAR: usize = 3;
    let mut window = b.chars();
    // Column j of row i lives at j - i + 3, with sentinels at either end.
    let mut row = [FAR, FAR, FAR, 0, 1, 2, FAR];
    let mut len = 0usize;
    for (offset, ca) in a.char_indices() {
        len += 1;
        let mut next = [FAR; 7];
        if len <= 2 {
            next[3 - len] = len;
        }
        let start = 4usize.saturating_sub(len).max(1);
        for (k, cb) in (start..=5).zip(window.clone()) {
            let same = ca == cb || (ignore_ascii_case && ca.eq_ignore_ascii_case(&cb));
            next[k] = (row[k] + usize::from(!same))
                .min(next[k - 1] + 1)
                .min(row[k + 1] + 1);
        }
        if next.iter().all(|&d| d >= FAR) {
            return Err(&a[..offset + ca.len_utf8()]);
        }
        row = next;
        if len >= 3 {
            window.next();
        }
    }
    // The window now starts at column max(0, len - 2).
    let end = 3 - len.min(2) + window.take(5).count();
    Ok(row.get(end).copied().unwrap_or(FAR).min(FAR))
}

/// `true` when the token that follows the name at `range` is an opening parenthesis.
pub(crate) fn followed_by_paren(root: &L4gRoot, range: TextRange) -> bool {
    root.syntax()
        .token_at_offset(range.end())
        .left_biased()
        .and_then(|token| token.next_token())
        .is_some_and(|next| next.kind() == L4gSyntaxKind::L_PAREN)
}

/// The SQL statements of `Execsql` and `For ... Sql` that `test` accepts, as the ranges of the statements.
pub(crate) fn sql_findings(
    model: &biome_l4g_semantic::SemanticModel,
    test: impl Fn(&biome_l4g_semantic::assembly::SqlStatement, &crate::sql_checks::SqlView) -> bool,
) -> Box<[TextRange]> {
    model
        .sql_with_tokens()
        .filter(|(s, tokens)| {
            test(
                s,
                &crate::sql_checks::SqlView::new(&s.text, tokens, s.dialect()),
            )
        })
        .map(|(s, _)| s.range)
        .collect()
}

/// The names that carry input into the text of `statement`: the names read by its marked pieces that hold input text.
pub(crate) fn marked_names(
    model: &biome_l4g_semantic::SemanticModel,
    statement: &biome_l4g_semantic::assembly::SqlStatement,
) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for piece in statement.pieces.iter().filter(|p| p.marked) {
        if let biome_l4g_semantic::assembly::SqlPieceKind::Placeholder { names: read } = &piece.kind
        {
            for name in read {
                if model.taint().is_marked_text(name) && !names.contains(name) {
                    names.push(name.clone());
                }
            }
        }
    }
    names
}

/// Borrow identifiers outside double-quoted literals, including names in brackets.
/// The taint lookup accepts the original case and can stop at the first match.
pub(crate) fn identifiers(text: &str) -> impl Iterator<Item = &str> {
    text.split('"')
        .step_by(2)
        .flat_map(|part| part.split(|c: char| !c.is_ascii_alphanumeric() && c != '_'))
        .map(|word| word.trim_start_matches(|c: char| c.is_ascii_digit()))
        .filter(|word| !word.is_empty())
}

#[test]
fn identifiers_skip_quotes_and_leading_digits() {
    assert_eq!(
        identifiers(r#"12abc [F:Field] 34 _x1 "hidden" tail "unfinished"#).collect::<Vec<_>>(),
        ["abc", "F", "Field", "_x1", "tail"]
    );
}

/// The text after the first `=` that is outside quotes and brackets: the right-hand side of an assignment.
pub(crate) fn assignment_rhs(text: &str) -> &str {
    let mut depth = 0i32;
    let mut quoted = false;
    for (i, c) in text.char_indices() {
        if c == '"' {
            quoted = !quoted;
        } else if !quoted {
            if c == '(' || c == '[' {
                depth += 1;
            } else if c == ')' || c == ']' {
                depth -= 1;
            } else if c == '=' && depth == 0 {
                return text[i + 1..].trim();
            }
        }
    }
    ""
}

/// The values of the double-quoted string literals in `node`, with `""` read as one quote.
pub(crate) fn string_literals(node: &L4gSyntaxNode) -> Vec<String> {
    node.descendants_tokens(Direction::Next)
        .filter(|t| t.kind() == L4gSyntaxKind::L4G_STRING_LITERAL)
        .filter_map(|t| {
            let text = t.text_trimmed();
            let inner = text.strip_prefix('"')?.strip_suffix('"')?;
            Some(inner.replace("\"\"", "\""))
        })
        .collect()
}
