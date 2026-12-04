//! The recursive descent parser.
//!
//! Every path that recurses is bounded, and `tests/depth.rs` runs each on a long input:
//!
//! - Blocks (`Subprog`, `Funprog`, `If`, `Case`, `For`, `While`, `Repeat`, methods) and a transaction (`Trbegin` to
//!   `Commit`): each counts one level with `with_nesting`.
//! - Parentheses, argument lists, `func` expressions, `Not` and each operator of a run of `-`, `+` and `!`: each counts
//!   one level in `expression.rs`.
//! - A chain of binary operators, `.NAME` members, `(args)` calls, `Else If` and `When` is a loop that builds a left
//!   nested tree and does not recurse, so it is bounded by the tree depth limit of `biome_parser` (3072, with the
//!   diagnostic "Syntax nesting exceeds maximum depth of 3072."), as in Biome.
//!
//! `MAX_DEPTH` is 200 for the counted paths. The reference states no depth: the limit is a safety bound that keeps the
//! recursive descent far under what a 512 KB stack tolerates.
//!
//! A few rules look ahead on the line to choose between two readings. Every one stops at the end of the line, and a
//! line is lexed once, so the lookahead is bounded by the line; the scan for an `Endif` is kept, so a line of many `:`
//! is scanned once (`lookahead.rs`).

mod expression;
mod lookahead;
mod parse_error;
mod recovery;
mod sets;
mod statement;

use crate::lexer::L4gLexer;
use crate::token_source::L4gTokenSource;
use biome_diagnostics::console::fmt::Display;
use biome_diagnostics::location::AsSpan;
use biome_l4g_syntax::L4gSyntaxKind::{self, *};
use biome_parser::ParserContext;
use biome_parser::diagnostic::{ParseDiagnostic, merge_diagnostics};
use biome_parser::event::Event;
use biome_parser::prelude::*;
use biome_parser::token_source::{NthToken, Trivia};
use biome_rowan::TextRange;

pub(crate) use lookahead::EndifScan;
pub(crate) use sets::{
    ASSIGNMENT_OPERATOR_SET, BLOCK_WORD_SET, CLAUSE_SET, DATABASE_VERB_SET, DECLARATION_SCOPE_SET,
    NAME_SET, STATEMENT_END_SET, TYPE_SET, TYPED_CLAUSE_SET,
};
pub(crate) use statement::parse_root;

/// The blocks that hold a statement list. A closing word ends a list only when its block is open.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Block {
    Subprogram,
    If,
    Case,
    While,
    Repeat,
    For,
}

pub(crate) struct L4gParser<'source> {
    context: ParserContext<L4gSyntaxKind>,
    source: L4gTokenSource<'source>,
    /// The text being parsed, for the diagnostics.
    text: &'source str,
    /// The blocks being parsed, outermost first. See `with_block`.
    blocks: Vec<Block>,
    /// How many nested blocks, parentheses, calls and `Not` operators are being parsed. See `MAX_DEPTH`.
    depth: usize,
    /// `true` once the depth limit was reported, until the depth falls back under the limit: one diagnostic per excursion.
    depth_reported: bool,
    /// The last scan for an `Endif` on a line, see `has_endif_on_line`.
    endif_scan: Option<EndifScan>,
}

/// The deepest nesting of blocks, parentheses, calls and `Not` operators that is parsed.
pub(crate) const MAX_DEPTH: usize = 200;

impl<'source> L4gParser<'source> {
    pub fn new(source: &'source str) -> Self {
        Self {
            context: ParserContext::default(),
            source: L4gTokenSource::from_str(source),
            text: source,
            blocks: Vec::new(),
            depth: 0,
            depth_reported: false,
            endif_scan: None,
        }
    }

    /// Runs `parse` one level deeper. Returns `None`, with one diagnostic per excursion, when the limit is reached and
    /// `parse` did not run; the caller then skips the rest of the line into a bogus node.
    pub(crate) fn with_nesting<T>(&mut self, parse: impl FnOnce(&mut Self) -> T) -> Option<T> {
        if self.depth >= MAX_DEPTH {
            if !self.depth_reported {
                self.depth_reported = true;
                let range = self.cur_range();
                self.error(
                    self.err_builder(format!("Nesting is deeper than {MAX_DEPTH} levels."), range)
                        .with_hint("Split the code into subprograms."),
                );
            }
            return None;
        }
        self.depth += 1;
        let parsed = parse(self);
        self.depth -= 1;
        if self.depth < MAX_DEPTH {
            self.depth_reported = false;
        }
        Some(parsed)
    }

    /// Runs `parse` with `block` open, so a closing word of that block ends the lists inside it, and closes it again.
    pub(crate) fn with_block<T>(&mut self, block: Block, parse: impl FnOnce(&mut Self) -> T) -> T {
        self.blocks.push(block);
        let parsed = parse(self);
        self.blocks.pop();
        parsed
    }

    /// `true` if `block` is open.
    pub(crate) fn is_block_open(&self, block: Block) -> bool {
        self.blocks.contains(&block)
    }

    /// The innermost open block.
    pub(crate) fn innermost_block(&self) -> Option<Block> {
        self.blocks.last().copied()
    }

    /// The start offset of the token `n` places ahead, or the end of the text past the end.
    fn nth_start(&mut self, n: usize) -> biome_rowan::TextSize {
        let end = biome_rowan::TextSize::of(self.text);
        NthToken::<L4gLexer>::nth_range(&mut self.source, n).map_or(end, |range| range.start())
    }

    pub fn finish(self) -> (Vec<Event<L4gSyntaxKind>>, Vec<ParseDiagnostic>, Vec<Trivia>) {
        let (trivia, lexer_diagnostics) = self.source.finish();
        let (events, parse_diagnostics) = self.context.finish();
        // Every rule reports at the point it has reached, so the diagnostics are already in source order.
        debug_assert!(
            parse_diagnostics
                .windows(2)
                .all(|pair| pair[0].span().map(|span| span.start())
                    <= pair[1].span().map(|span| span.start())),
            "the parser reported a diagnostic out of order"
        );

        (
            events,
            merge_diagnostics(lexer_diagnostics, parse_diagnostics),
            trivia,
        )
    }
}

impl<'source> Parser for L4gParser<'source> {
    type Kind = L4gSyntaxKind;
    type Source = L4gTokenSource<'source>;

    fn context(&self) -> &ParserContext<Self::Kind> {
        &self.context
    }

    fn context_mut(&mut self) -> &mut ParserContext<Self::Kind> {
        &mut self.context
    }

    fn source(&self) -> &Self::Source {
        &self.source
    }

    fn source_mut(&mut self) -> &mut Self::Source {
        &mut self.source
    }

    /// A range that ends in a line end is an empty range at the line end, so a diagnostic never reaches into the next line.
    fn err_builder(&self, message: impl Display, span: impl AsSpan) -> ParseDiagnostic {
        let text = self.text;
        let range = span.as_span().map(|range| {
            let start = usize::from(range.start());
            let end = usize::from(range.end()).min(text.len());
            if text
                .get(start..end)
                .is_some_and(|slice| !slice.is_empty() && slice.starts_with(['\n', '\r']))
            {
                TextRange::empty(range.start())
            } else {
                range
            }
        });
        ParseDiagnostic::new(message, range)
    }
}

/// What a `Default` is, read from the token after it. This is the one place that decides it: the end of a statement,
/// the end of a list and the choice of rule all ask.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum DefaultUse {
    /// The clause of a `Case`: `Default` alone, or followed by anything else.
    CaseClause,
    /// `Default Mask [M:X]`
    Mask,
    /// `Default File [ALIAS]`
    File,
    /// `Default Local`, `Default Global`
    Scope,
    /// `Default [ALIAS] ...`, a loose instruction
    Alias,
}

pub(crate) fn default_use(next: L4gSyntaxKind) -> DefaultUse {
    match next {
        MASK_KW => DefaultUse::Mask,
        FILE_KW => DefaultUse::File,
        LOCAL_KW | GLOBAL_KW => DefaultUse::Scope,
        L_BRACK => DefaultUse::Alias,
        _ => DefaultUse::CaseClause,
    }
}

/// `true` if the token `n` places ahead is the `Default` of a `Case` clause.
pub(crate) fn is_nth_at_case_default(p: &mut L4gParser, n: usize) -> bool {
    p.nth(n) == DEFAULT_KW && default_use(p.nth(n + 1)) == DefaultUse::CaseClause
}

/// `true` if the token `n` places ahead is a statement end.
pub(crate) fn is_nth_at_statement_end(p: &mut L4gParser, n: usize) -> bool {
    is_nth_at_case_default(p, n) || STATEMENT_END_SET.contains(p.nth(n))
}

/// `true` if the current token ends the statement being parsed.
pub(crate) fn is_at_statement_end(p: &mut L4gParser) -> bool {
    is_nth_at_statement_end(p, 0)
}

#[inline]
pub(crate) fn is_at_name(p: &L4gParser) -> bool {
    p.at_ts(NAME_SET)
}

/// `true` if the token `n` places ahead is the name `word`, in any case. The words that have no kind of their own are
/// read through here.
pub(crate) fn is_nth_at_word(p: &mut L4gParser, n: usize, word: &str) -> bool {
    p.nth(n) == IDENT
        && p.nth_text::<L4gLexer>(n)
            .is_some_and(|text| text.eq_ignore_ascii_case(word))
}

/// `true` at a `,` or the end of the statement: where a list of declarators or mask names goes on or stops.
pub(crate) fn is_at_comma_or_statement_end(p: &mut L4gParser) -> bool {
    p.at(COMMA) || is_at_statement_end(p)
}

/// `true` at a `,`, a `)` or the end of the statement: where a list inside parentheses goes on or stops.
pub(crate) fn is_at_comma_or_close_paren(p: &mut L4gParser) -> bool {
    p.at_ts(token_set![COMMA, R_PAREN]) || is_at_statement_end(p)
}

/// `true` at a `)` or the end of the statement: where a list inside parentheses ends.
pub(crate) fn is_at_close_paren(p: &mut L4gParser) -> bool {
    p.at(R_PAREN) || is_at_statement_end(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_default_is_read_from_the_word_after_it() {
        assert_eq!(default_use(MASK_KW), DefaultUse::Mask);
        assert_eq!(default_use(FILE_KW), DefaultUse::File);
        assert_eq!(default_use(LOCAL_KW), DefaultUse::Scope);
        assert_eq!(default_use(GLOBAL_KW), DefaultUse::Scope);
        assert_eq!(default_use(L_BRACK), DefaultUse::Alias);
        assert_eq!(default_use(EOL), DefaultUse::CaseClause);
        assert_eq!(default_use(IDENT), DefaultUse::CaseClause);
    }

    #[test]
    fn only_a_case_clause_default_ends_a_statement() {
        let mut p = L4gParser::new("Default Mask\nDefault\n");
        assert!(!is_nth_at_case_default(&mut p, 0));
        assert!(!is_nth_at_statement_end(&mut p, 0));
        let mut p = L4gParser::new("Default\n");
        assert!(is_nth_at_case_default(&mut p, 0));
        assert!(is_nth_at_statement_end(&mut p, 0));
    }
}
