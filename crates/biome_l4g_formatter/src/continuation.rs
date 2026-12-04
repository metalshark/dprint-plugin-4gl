//! The `&` continuation: reads the `&` of the source and wraps a statement that is longer than the line width onto
//! `&` continuation lines.
//!
//! A wrapped statement continues on lines that start with `&`, in the column of the statement. A line is broken after
//! a comma or before a binary operator, outermost first. Strings are never split. Widths are display columns.
//!
//! The `&` of the source is trivia (a whitespace piece, told apart by `L4gTriviaPieceExt::is_continuation`). Every
//! question the formatter asks about one is answered here, from the one reading of a run of trivia, `read_amps`.

use biome_l4g_syntax::{L4gLanguage, L4gSyntaxKind, L4gSyntaxToken, L4gTriviaPieceExt};
use biome_rowan::SyntaxTriviaPiece;
use unicode_width::UnicodeWidthStr;

/// The display columns of a text.
pub(crate) fn display_width(text: &str) -> usize {
    UnicodeWidthStr::width(text)
}

/// A line end that a `&` ends.
#[derive(Debug)]
pub(crate) struct AmpLine {
    /// The end offset of the `&`.
    pub end: usize,
    /// The `&` was open before the run (the carry), not written in it.
    pub carried: bool,
}

/// The `&` of one run of trivia.
#[derive(Debug, Default)]
pub(crate) struct Amps {
    /// The run holds a `&`.
    pub any: bool,
    /// The line ends of the run that a `&` ends, in order.
    pub lines: Vec<AmpLine>,
    /// The end of the `&` still open at the end of the run: no line end follows it yet.
    pub open: Option<usize>,
}

/// Reads the `&` of `trivia`. `carry` is the end of the `&` the token before left open, if any.
pub(crate) fn read_amps(
    pieces: impl Iterator<Item = SyntaxTriviaPiece<L4gLanguage>>,
    carry: Option<usize>,
) -> Amps {
    let mut amps = Amps {
        open: carry,
        ..Amps::default()
    };
    let mut carried = carry.is_some();
    for piece in pieces {
        if piece.is_continuation() {
            amps.any = true;
            amps.open = Some(usize::from(piece.text_range().end()));
            carried = false;
        } else if piece.is_newline()
            && let Some(end) = amps.open.take()
        {
            amps.lines.push(AmpLine { end, carried });
        }
    }
    amps
}

/// The end of the last `&` that ends a physical line inside the statement made of `tokens`, if any. `after` is the
/// token that follows the statement.
///
/// A `&` that ends a physical line continues the statement: the line end that follows it is in the trivia of the
/// next token. A `&` that opens and ends in the leading trivia of the first token is on a line of its own, above the
/// statement, and is not counted. The `&` left open by the line above is not carried into the first token. A `&` at
/// the very end of the file has no line end after it: the line still continues up to it.
pub(crate) fn statement_continuation_end(
    tokens: &[L4gSyntaxToken],
    after: Option<&L4gSyntaxToken>,
) -> Option<usize> {
    let mut end: Option<usize> = None;
    let mut note = |amps: &Amps, stray: bool| {
        for line in amps.lines.iter().filter(|l| !stray || l.carried) {
            end = Some(end.map_or(line.end, |e| e.max(line.end)));
        }
    };
    let mut carry: Option<usize> = None;
    for (i, token) in tokens.iter().enumerate() {
        note(&read_amps(token.leading_trivia().pieces(), carry), i == 0);
        let trailing = read_amps(token.trailing_trivia().pieces(), None);
        note(&trailing, false);
        carry = trailing.open;
    }
    if let Some(next) = after {
        let leading = read_amps(next.leading_trivia().pieces(), carry);
        note(&leading, false);
        carry = leading.open;
    }
    if let Some(open) = carry
        && after.is_none_or(|a| a.kind() == L4gSyntaxKind::EOF)
    {
        end = Some(end.map_or(open, |e| e.max(open)));
    }
    end
}

/// What the `&` above the first token of a line decide.
#[derive(Debug)]
pub(crate) struct AmpsAbove {
    /// The `&` that end their line before the token start no statement: each is written as a line of its own (the end
    /// of the file counts a `&` with no line end after it). A `&` at the start of a line joins the line above, so
    /// after a written line they follow a blank line, whatever `maxBlankLines` says.
    pub stray: usize,
    /// The token follows line ends or `:` separators after a token, with a `&` among them: the line above is written
    /// as it is, and that `&` would join the line of the token to it, so a blank line goes between.
    pub joins: bool,
}

/// Reads the `&` above `token`, the first token of a line.
pub(crate) fn amps_above(token: &L4gSyntaxToken) -> AmpsAbove {
    use L4gSyntaxKind::{COLON, EOF, EOL, UNICODE_BOM};
    let leading = || token.leading_trivia().pieces();
    let has_amp = |t: &L4gSyntaxToken, in_leading: bool| {
        let pieces = if in_leading {
            t.leading_trivia().pieces()
        } else {
            t.trailing_trivia().pieces()
        };
        read_amps(pieces, None).any
    };
    // A line end before the first `&` ends the statement above, if that is still open, and that statement then owns
    // every `&` here.
    let open_above = token
        .prev_token()
        .is_some_and(|p| !matches!(p.kind(), EOL | COLON | UNICODE_BOM));
    let owned = open_above
        && read_amps(leading(), Some(0))
            .lines
            .first()
            .is_some_and(|l| l.carried);
    let stray = if owned {
        0
    } else {
        let amps = read_amps(leading(), None);
        amps.lines.len() + usize::from(amps.open.is_some() && token.kind() == EOF)
    };
    let mut before = token.prev_token();
    let mut separated = false;
    let mut amp = false;
    while let Some(p) = before.as_ref().filter(|p| matches!(p.kind(), COLON | EOL)) {
        separated = true;
        amp |= has_amp(p, true) || has_amp(p, false);
        before = p.prev_token();
    }
    let joins = separated && before.is_some_and(|b| amp || has_amp(&b, false));
    AmpsAbove { stray, joins }
}

/// A line written as it is continues onto the next line when it ends with a `&` and holds no `#`: with a `#` the `&`
/// may sit in a comment, which continues nothing.
pub(crate) fn text_continues(line: &str) -> bool {
    line.ends_with('&') && !line.contains('#')
}

#[derive(Debug, Clone)]
pub(crate) struct LineToken {
    pub text: String,
    /// A space goes before this token (ignored on the first token of a line).
    pub space: bool,
    /// The exact blanks that go before this token, when the source spacing is kept (command arguments).
    pub gap: Option<String>,
    /// Paren depth: a `(` or `)` itself counts as outside its own pair.
    pub depth: i32,
    /// A line may be broken after this token (a comma).
    pub break_after: bool,
    /// A line may be broken before this token (a binary operator).
    pub break_before: bool,
    pub open_paren: bool,
}

/// The blanks that go before a token that is not first on its line: the exact source blanks, one space, or none.
fn gap(tok: &LineToken) -> &str {
    match &tok.gap {
        Some(gap) => gap,
        None if tok.space => " ",
        None => "",
    }
}

/// The text of the tokens as written on one line: the blanks before each token but the first, and its text.
pub(crate) fn join<'a>(toks: impl IntoIterator<Item = &'a LineToken>) -> String {
    let mut s = String::new();
    for (i, t) in toks.into_iter().enumerate() {
        if i > 0 {
            s.push_str(gap(t));
        }
        s.push_str(&t.text);
    }
    s
}

fn cols(toks: &[LineToken]) -> usize {
    display_width(&join(toks))
}

/// A step of the `fill` that wraps a statement, written before the token it is attached to.
///
/// A statement is wrapped as Biome wraps a list: a `fill` of the pieces between the break points of the lowest
/// parenthesis depth, each piece a `fill` of the pieces between its own break points, so the printer packs as many
/// pieces on a line as fit and breaks the rest. A line that breaks goes on with a `&` in the column of the statement,
/// then `pad` blanks, so the text starts at the continuation column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Step {
    /// A comment ends the line before this token, so the line breaks here and continues with the `&`.
    Break { pad: usize },
    /// A fill starts, and its first entry starts at this token.
    Open,
    /// The next entry of the fill starts at this token, after a separator: `gap` when the line does not break, a
    /// line break and the `&` when it does.
    Next { gap: String, pad: usize },
}

/// The steps around each token of a statement: `steps[i]` is written before token `i`, and `close[i]` fills end after
/// it (an entry and a fill each).
#[derive(Debug, Default)]
pub(crate) struct Wrapping {
    pub steps: Vec<Vec<Step>>,
    pub close: Vec<usize>,
}

/// Plans the fills that wrap the tokens of one statement that starts at display column `indent_cols`. `forced` lists
/// the token indexes before which a line must end (a comment follows the token before): each piece between them is
/// wrapped on its own.
///
/// The continuation column is the one thing measured here: it depends on the width of the pieces of the whole
/// statement (see `align_column`). Where a line breaks is the printer's decision.
pub(crate) fn wrapping(
    toks: &[LineToken],
    indent_cols: usize,
    width: usize,
    forced: &[usize],
) -> Wrapping {
    let cont = align_column(toks, indent_cols, width).unwrap_or(indent_cols + 4);
    // The `&` stands in the column of the statement, and the text of the line follows it at `cont`.
    let pad = cont.saturating_sub(indent_cols + 1);
    let mut wrapping = Wrapping {
        steps: vec![Vec::new(); toks.len()],
        close: vec![0; toks.len()],
    };
    let mut bounds = vec![0];
    bounds.extend_from_slice(forced);
    bounds.push(toks.len());
    for (k, w) in bounds.windows(2).enumerate() {
        if k > 0 {
            wrapping.steps[w[0]].push(Step::Break { pad });
        }
        nest(toks, w[0], w[1], pad, &mut wrapping);
    }
    wrapping
}

/// A fill over the pieces of `toks[lo..hi]` between the break points of its lowest parenthesis depth, each piece
/// wrapped in turn at its own break points. Nothing is added to a range without a break point.
fn nest(toks: &[LineToken], lo: usize, hi: usize, pad: usize, out: &mut Wrapping) {
    let cands = candidates(&toks[lo..hi]);
    let Some(dmin) = cands.iter().map(|c| c.1).min() else {
        return;
    };
    out.steps[lo].push(Step::Open);
    let cuts = cands.iter().filter(|c| c.1 == dmin).map(|c| lo + c.0);
    let mut start = lo;
    for cut in cuts.chain([hi]) {
        if start > lo {
            out.steps[start].push(Step::Next {
                gap: gap(&toks[start]).to_string(),
                pad,
            });
        }
        nest(toks, start, cut, pad, out);
        start = cut;
    }
    out.close[hi - 1] += 1;
}

/// The break points of `toks`: the index of the token a line may start at (after a comma, or before a binary
/// operator), with the parenthesis depth of the break.
fn candidates(toks: &[LineToken]) -> Vec<(usize, i32)> {
    let mut out = Vec::new();
    for i in 1..toks.len() {
        if toks[i - 1].break_after {
            out.push((i, toks[i - 1].depth));
        } else if toks[i].break_before {
            out.push((i, toks[i].depth));
        }
    }
    out
}

/// The column the continuation lines align to: the first argument of the outermost call. It is used only when every
/// piece between two break points fits the line width from that column on.
fn align_column(toks: &[LineToken], indent_cols: usize, width: usize) -> Option<usize> {
    let cands = candidates(toks);
    let dmin = cands.iter().map(|c| c.1).min()?;
    if dmin < 1 {
        return None;
    }
    let first = cands.iter().find(|c| c.1 == dmin)?.0;
    let open = (0..first)
        .rev()
        .find(|&i| toks[i].open_paren && toks[i].depth == dmin - 1)?;
    let col = indent_cols + cols(&toks[..=open]);
    let cuts: Vec<usize> = cands.iter().filter(|c| c.1 == dmin).map(|c| c.0).collect();
    let mut lo = cuts[0];
    let mut longest = 0;
    for &cut in cuts[1..].iter().chain(std::iter::once(&toks.len())) {
        longest = longest.max(cols(&toks[lo..cut]));
        lo = cut;
    }
    (col + longest <= width).then_some(col)
}

#[cfg(test)]
mod tests {
    use super::{LineToken, Step, Wrapping, join, wrapping};

    fn tok(text: &str, space: bool, depth: i32) -> LineToken {
        LineToken {
            text: text.to_string(),
            space,
            gap: None,
            depth,
            break_after: false,
            break_before: false,
            open_paren: false,
        }
    }

    /// A token a line may be broken after.
    fn comma(text: &str, space: bool) -> LineToken {
        LineToken {
            break_after: true,
            ..tok(text, space, 1)
        }
    }

    /// `X = FUNC(AAAA, BBBB, CCCC)`: a call whose arguments are comma break points inside one parenthesis.
    fn call() -> Vec<LineToken> {
        vec![
            tok("X", false, 0),
            tok("=", true, 0),
            LineToken {
                open_paren: true,
                ..tok("FUNC(", true, 0)
            },
            comma("AAAA,", false),
            comma("BBBB,", true),
            tok("CCCC)", true, 1),
        ]
    }

    /// The steps of a wrapping as `index: step ...` and `index: close` for the tokens that have any.
    fn program(wrapping: &Wrapping) -> Vec<String> {
        let mut out = Vec::new();
        for (i, steps) in wrapping.steps.iter().enumerate() {
            let words: Vec<String> = steps
                .iter()
                .map(|step| match step {
                    Step::Break { pad } => format!("break({pad})"),
                    Step::Open => "open".to_string(),
                    Step::Next { gap, pad } => format!("next({gap:?}, {pad})"),
                })
                .chain((0..wrapping.close[i]).map(|_| "close".to_string()))
                .collect();
            if !words.is_empty() {
                out.push(format!("{i}: {}", words.join(" ")));
            }
        }
        out
    }

    #[test]
    fn a_call_is_a_fill_of_its_arguments_aligned_to_the_first_one() {
        // `X = FUNC(` is 9 columns: the continuation lines start there, after the `&` and 8 blanks.
        assert_eq!(
            program(&wrapping(&call(), 0, 20, &[])),
            ["0: open", "4: next(\" \", 8)", "5: next(\" \", 8) close"]
        );
    }

    #[test]
    fn a_statement_without_a_break_point_is_not_wrapped() {
        assert!(
            program(&wrapping(
                &[tok("X", false, 0), tok("=", true, 0)],
                0,
                20,
                &[]
            ))
            .is_empty()
        );
    }

    #[test]
    fn a_forced_break_starts_a_fill_of_its_own() {
        // The first piece, `X = FUNC(AAAA,`, has no break point inside it, so it is not a fill.
        assert_eq!(
            program(&wrapping(&call(), 2, 80, &[4])),
            ["4: break(8) open", "5: next(\" \", 8) close"]
        );
    }

    #[test]
    fn a_source_gap_is_kept_and_counted() {
        let mut toks = call();
        toks[4].gap = Some("   ".to_string());
        assert_eq!(join(&toks), "X = FUNC(AAAA,   BBBB, CCCC)");
        assert_eq!(
            program(&wrapping(&toks, 0, 20, &[])),
            ["0: open", "4: next(\"   \", 8)", "5: next(\" \", 8) close"]
        );
    }

    /// A parenthesis inside a piece makes the piece a fill of its own, one level in: `F(G(a, b), c)`.
    #[test]
    fn a_nested_call_is_a_nested_fill() {
        let open = |text, depth| LineToken {
            open_paren: true,
            ..tok(text, false, depth)
        };
        let toks = vec![
            open("F(", 0),
            open("G(", 1),
            LineToken {
                depth: 2,
                ..comma("a,", false)
            },
            tok("b)", true, 1),
            comma(",", false),
            tok("c)", true, 0),
        ];
        assert_eq!(
            program(&wrapping(&toks, 0, 10, &[])),
            [
                "0: open open",
                "3: next(\" \", 1)",
                "4: close",
                "5: next(\" \", 1) close"
            ]
        );
    }
}
