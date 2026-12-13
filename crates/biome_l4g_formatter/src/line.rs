//! The layout of one line, decided before its tokens are written.
//!
//! L4G is line oriented, so what a token is written as (its case, the blank before it, whether a continuation
//! line starts at it) depends on the whole line it is in: its width, the comments inside it, the columns of its
//! declaration. `plan_line` plans a line from its tokens, once, before the first node is written (see `plans`), and the
//! per-node rules and the token rule then write the plan one token at a time.

use crate::L4gFormatOptions;
use crate::comments::{L4gComments, placed_comments};
use crate::continuation::{
    LineToken, Step, display_width, join, statement_continuation_end, wrapping,
};
use crate::declarations::{
    Cells, DeclClass, StatementToken, decl_cols, is_declaration, split_declarators,
};
use crate::facts::Facts;
use crate::spacing::TokenContext;
use biome_l4g_syntax::{L4gSyntaxKind::*, L4gSyntaxToken, TextSize};
use std::ops::Range;

/// What goes before a token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Before {
    /// The first token of a line, or a token written against the one before it.
    Nothing,
    /// One blank, which the printer drops before a line break.
    Space,
    /// The blanks of the source, kept (command arguments).
    Raw(String),
    /// Spaces that align a declaration column.
    Pad(usize),
}

/// How one token is written.
#[derive(Debug, Clone)]
pub(crate) struct Layout {
    pub before: Before,
    /// The token to write: the token rule writes its text in the case the options ask for (`case::token_text`).
    pub token: L4gSyntaxToken,
    /// The token starts the line: its leading comments were written above the line.
    pub first: bool,
    /// The fills that wrap the line, written before the token (it then has no `before`: a separator stands in for
    /// it) and closed after it.
    pub steps: Vec<Step>,
    pub close: usize,
}

/// One written line of tokens.
#[derive(Debug)]
pub(crate) struct WrittenLine {
    pub layouts: Vec<Layout>,
    /// The columns of a declaration, which the alignment of a run of declarations reads.
    pub cells: Option<Cells>,
}

/// What the planner decided for one line of the script.
#[derive(Debug)]
pub(crate) enum Planned {
    /// Kept as written: the source range of the line.
    Kept(Range<usize>),
    /// The tokens of the line, one `WrittenLine` per line written (several only when declarations are split).
    /// `class` is the kind of declaration the line holds, for the declaration group rule; `None` for any other line.
    Lines {
        lines: Vec<WrittenLine>,
        class: Option<DeclClass>,
    },
}

impl Planned {
    /// The kind of declaration the line holds.
    pub(crate) fn class(&self) -> Option<DeclClass> {
        match self {
            Self::Kept(_) => None,
            Self::Lines { class, .. } => *class,
        }
    }
}

/// What the planner reads of `token`: its text as the source spells it (the case rules never change the width of a
/// word, see `case::token_text`), the blank before it, and where a wrapped line may break at it. `prev` is the context
/// of the token before it in the statement (`None` for the first), `paren` the open parenthesis count, which the call
/// updates.
fn statement_token(
    token: &L4gSyntaxToken,
    source: &str,
    command: bool,
    prev: Option<TokenContext>,
    paren: &mut i32,
) -> StatementToken {
    let kind = token.kind();
    let parent = token.parent();
    let parent_kind = parent.as_ref().map_or(L4G_BOGUS, |p| p.kind());
    let grand = parent
        .as_ref()
        .and_then(|p| p.parent())
        .map_or(L4G_BOGUS, |g| g.kind());
    let text = token.text_trimmed().to_string();
    let adjacent = token
        .prev_token()
        .is_some_and(|p| p.text_trimmed_range().end() == token.text_trimmed_range().start());
    let context = TokenContext {
        kind,
        parent: parent_kind,
        grand,
        adjacent,
    };
    let space = prev.is_some_and(|p| crate::spacing::has_gap(p, context));
    let depth = match kind {
        L_PAREN => {
            let d = *paren;
            *paren += 1;
            d
        }
        R_PAREN => {
            *paren -= 1;
            *paren
        }
        _ => *paren,
    };
    // A command prints its arguments as written: the blanks between two tokens of its line are kept.
    let gap = if command && prev.is_some() {
        token.prev_token().and_then(|p| {
            let (a, b) = (
                usize::from(p.text_trimmed_range().end()),
                usize::from(token.text_trimmed_range().start()),
            );
            let blanks = source.get(a..b)?;
            (!blanks.is_empty() && blanks.chars().all(|c| c == ' ' || c == '\t'))
                .then(|| blanks.to_string())
        })
    } else {
        None
    };
    let line_token = LineToken {
        text,
        space,
        gap,
        depth,
        break_after: kind == COMMA,
        break_before: matches!(
            parent_kind,
            L4G_BINARY_EXPRESSION
                | L4G_WITH_ASSIGNMENT
                | L4G_KEY_VALUE_LIST
                | L4G_FOR_INDEX_HEADER
                | L4G_FOR_LIST_HEADER
        ),
        open_paren: kind == L_PAREN,
    };
    StatementToken {
        token: token.clone(),
        line_token,
        context,
        decl: None,
    }
}

/// The start of the declarator that holds `token`, if any.
fn declarator_of(token: &L4gSyntaxToken) -> Option<TextSize> {
    token
        .ancestors()
        .find(|n| matches!(n.kind(), L4G_DECLARATOR | L4G_MASK_DECLARATOR))
        .map(|n| n.text_trimmed_range().start())
}

/// The layout of each token of a line before any wrapping: the blank the source or the spacing rule gives it, none
/// for the first.
fn layouts_of(toks: &[&StatementToken]) -> Vec<Layout> {
    toks.iter()
        .enumerate()
        .map(|(i, c)| Layout {
            before: match &c.line_token {
                _ if i == 0 => Before::Nothing,
                LineToken { gap: Some(gap), .. } => Before::Raw(gap.clone()),
                LineToken { space: true, .. } => Before::Space,
                _ => Before::Nothing,
            },
            token: c.token.clone(),
            first: i == 0,
            steps: Vec::new(),
            close: 0,
        })
        .collect()
}

/// The comments inside the line of `tokens`: for each, the number of tokens before it (a comment in the leading
/// trivia of token `i` has `i` before it, one in its trailing trivia `i + 1`), read from the placed comments. The
/// comments in the leading trivia of the first token are above the line and are not counted.
fn comment_positions(comments: &L4gComments, tokens: &[L4gSyntaxToken]) -> Vec<usize> {
    let mut at = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        if i > 0 {
            at.extend(placed_comments(comments, token, true).iter().map(|_| i));
        }
        at.extend(
            placed_comments(comments, token, false)
                .iter()
                .map(|_| i + 1),
        );
    }
    // Trailing comments at i and leading comments at i + 1 share the same position.
    at
}

/// The tokens from `first` to `last`, in source order.
fn tokens_between(first: &L4gSyntaxToken, last: &L4gSyntaxToken) -> Vec<L4gSyntaxToken> {
    let mut tokens = vec![first.clone()];
    let mut cur = first.clone();
    while &cur != last {
        match cur.next_token() {
            Some(next) => {
                tokens.push(next.clone());
                cur = next;
            }
            None => break,
        }
    }
    tokens
}

/// Plans the line that runs from the token `from` to the token `to` (one statement or block header) written at
/// `depth`. This is the one planner: every line is planned here, once, and the plan is what the rules write.
///
/// A line that an ignore region of the facts starts inside ends where the region starts (the region is written as it
/// is). A line with a token inside a bogus node is kept as written.
pub(crate) fn plan_line(
    options: &L4gFormatOptions,
    comments: &L4gComments,
    facts: &Facts,
    from: &L4gSyntaxToken,
    to: &L4gSyntaxToken,
    depth: usize,
) -> Option<Planned> {
    let source = facts.source.as_str();
    let in_range = |off: usize| facts.ignored_at(off).is_some();
    let mut tokens: Vec<L4gSyntaxToken> = tokens_between(from, to)
        .into_iter()
        .filter(|t| !matches!(t.kind(), UNICODE_BOM | EOL | EOF))
        .collect();
    let mut after = to.next_token();
    let region_at = |t: &L4gSyntaxToken| {
        in_range(usize::from(t.text_trimmed_range().start()))
            || placed_comments(comments, t, true)
                .iter()
                .any(|c| in_range(usize::from(c.piece().text_range().start())))
    };
    if !facts.verbatim.is_empty()
        && let Some(cut) = tokens.iter().skip(1).position(region_at).map(|i| i + 1)
    {
        after = Some(tokens[cut].clone());
        tokens.truncate(cut);
    }
    let after = after.as_ref();
    let first = tokens.first()?;
    let last = tokens.last()?;
    let stmt_kind = first.parent().map_or(L4G_BOGUS, |p| p.kind());
    let continuation_end = statement_continuation_end(&tokens, after);
    let command = stmt_kind == L4G_COMMAND_STATEMENT;
    let mut paren = 0i32;
    let mut statement_tokens: Vec<StatementToken> = Vec::with_capacity(tokens.len());
    for token in &tokens {
        let statement_token = statement_token(
            token,
            source,
            command,
            statement_tokens.last().map(|p| p.context),
            &mut paren,
        );
        statement_tokens.push(statement_token);
    }
    let bogus = continuation_end.is_some()
        || tokens
            .iter()
            .any(|t| facts.in_bogus(usize::from(t.text_range().start())));
    // Comments inside the statement: one per break point at most, and one after the last token.
    let n = statement_tokens.len();
    let at = comment_positions(comments, &tokens);
    let ambiguous = at.windows(2).any(|w| w[0] == w[1]);
    if bogus || ambiguous {
        let start = usize::from(first.text_trimmed_range().start());
        let end = usize::from(last.text_range().end()).max(continuation_end.unwrap_or(0));
        return Some(Planned::Kept(start..end));
    }
    let forced: Vec<usize> = at.iter().copied().filter(|a| *a < n).collect();
    let no_wrap = command;
    let splits = options.split_declarations
        && forced.is_empty()
        && is_declaration(stmt_kind, statement_tokens.first().map(|t| t.context.kind));
    if splits {
        // Only a declaration needs its declarators, so no other statement walks up from every token.
        for (statement_token, token) in statement_tokens.iter_mut().zip(&tokens) {
            statement_token.decl = declarator_of(token);
        }
    }
    let groups: Vec<Vec<&StatementToken>> = if splits {
        split_declarators(&statement_tokens)
    } else {
        vec![statement_tokens.iter().collect()]
    };
    let icols = options.indent_columns(depth);
    let mut class = None;
    let mut lines: Vec<WrittenLine> = Vec::new();
    for g in groups {
        let mut layouts = layouts_of(&g);
        let mut cells = None;
        let line_tokens = || g.iter().map(|c| &c.line_token);
        if !forced.is_empty()
            || (!no_wrap && icols + display_width(&join(line_tokens())) > options.width())
        {
            let toks: Vec<LineToken> = line_tokens().cloned().collect();
            apply_wrapping(&mut layouts, &toks, icols, options.width(), &forced);
        } else {
            cells = decl_cols(&stmt_kind, &g);
            class = class.or(cells.as_ref().map(|c: &Cells| c.class));
        }
        lines.push(WrittenLine { layouts, cells });
    }
    Some(Planned::Lines { lines, class })
}

/// Wraps the line as a `fill` (see `Step`): the steps go onto the tokens they come before, and the separator of an
/// entry stands in for the blank before its first token.
fn apply_wrapping(
    layouts: &mut [Layout],
    toks: &[LineToken],
    icols: usize,
    width: usize,
    forced: &[usize],
) {
    let wrapping = wrapping(toks, icols, width, forced);
    for ((layout, steps), close) in layouts.iter_mut().zip(wrapping.steps).zip(wrapping.close) {
        if steps
            .iter()
            .any(|step| matches!(step, Step::Break { .. } | Step::Next { .. }))
        {
            layout.before = Before::Nothing;
        }
        layout.steps = steps;
        layout.close = close;
    }
}
