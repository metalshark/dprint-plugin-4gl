//! Ignore regions, read from the comment trivia of the tokens: `biome-ignore format:` (through
//! `biome_suppression`) or the words of a dprint host, as selected by `L4gIgnoreComments`. Each region is a source
//! range written as it is.

use crate::L4gIgnoreComments;
use crate::block::Shape;
use crate::source_lines::{line_start_of, starts_line};
use crate::verbatim::{VerbatimRange, VerbatimSource};
use biome_l4g_syntax::{L4gSyntaxKind::*, L4gSyntaxNode, L4gSyntaxToken};
use biome_rowan::Direction;
use biome_suppression::{SuppressionKind, parse_suppression_comment};

/// What an ignore comment asks for.
#[derive(Clone, Copy, PartialEq)]
enum Directive {
    /// Keep the statement below the comment.
    Single,
    /// Keep everything from the comment to its end comment, or to the end of its entry.
    Start,
    /// End the region a start comment opened.
    End,
}

/// A comment that holds a directive.
struct DirectiveComment {
    /// The source offset of the comment.
    start: usize,
    /// The length of the comment text, in bytes.
    len: usize,
    directive: Directive,
    /// The token whose trivia holds the comment.
    token: L4gSyntaxToken,
}

/// The word that opens a comment body: letters, digits, `_` and `-`, so `-startx` is not `-start`.
fn first_word(body: &str) -> &str {
    let end = body
        .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-'))
        .unwrap_or(body.len());
    &body[..end]
}

/// Biome's suppression comment for formatting, read with Biome's own parser (`biome_suppression`):
/// `biome-ignore[-start|-end] format: <reason>`. A comment without a reason or without the `format` category is
/// an ordinary comment here (Biome reports it as a diagnostic, which this formatter has no channel for), and
/// `biome-ignore-all` is not read.
fn biome_directive(text: &str) -> Option<Directive> {
    parse_suppression_comment(text)
        .filter_map(Result::ok)
        .find(|suppression| {
            suppression
                .categories
                .iter()
                .any(|(category, _, _)| category.name() == "format")
        })
        .and_then(|suppression| match suppression.kind {
            SuppressionKind::Classic => Some(Directive::Single),
            SuppressionKind::RangeStart => Some(Directive::Start),
            SuppressionKind::RangeEnd => Some(Directive::End),
            SuppressionKind::All => None,
        })
}

/// The directive the comment `text` holds, in the style the host configured.
fn directive(text: &str, style: &L4gIgnoreComments) -> Option<Directive> {
    let body = text.strip_prefix('#')?.trim_start();
    let L4gIgnoreComments::Dprint { node, start, end } = style else {
        return biome_directive(text);
    };
    let word = first_word(body);
    if word == node {
        Some(Directive::Single)
    } else if word == start {
        Some(Directive::Start)
    } else if word == end {
        Some(Directive::End)
    } else {
        None
    }
}

/// The ignore regions of the script, sorted and without overlaps.
pub(crate) fn ignore_ranges(
    root: &L4gSyntaxNode,
    source: &str,
    style: &L4gIgnoreComments,
    shape: &Shape,
) -> Vec<VerbatimRange> {
    let mut comments: Vec<DirectiveComment> = Vec::new();
    let mut eols: Vec<usize> = Vec::new();
    for token in root.descendants_tokens(Direction::Next) {
        for piece in token
            .leading_trivia()
            .pieces()
            .chain(token.trailing_trivia().pieces())
            .filter(|piece| piece.is_comments())
        {
            if let Some(directive) = directive(piece.text(), style) {
                comments.push(DirectiveComment {
                    start: usize::from(piece.text_range().start()),
                    len: piece.text().len(),
                    directive,
                    token: token.clone(),
                });
            }
        }
        if matches!(token.kind(), EOL | EOF) {
            eols.push(usize::from(token.text_trimmed_range().start()));
        }
    }
    if comments.is_empty() {
        return Vec::new();
    }
    // Entries are the `Subprog`, `Funprog` and top-level label statements. An open `-start` ends with its entry.
    let entry_starts = shape.entry_starts();
    let eol_from = |from: usize| {
        // `eols` is in source order.
        eols.get(eols.partition_point(|e| *e < from))
            .copied()
            .unwrap_or(source.len())
    };
    // `end_after[i]` is the nearest `End` comment that starts a line after comment `i`, so a `Start` finds its end
    // without a scan.
    let mut end_after: Vec<Option<usize>> = vec![None; comments.len()];
    let mut next_end = None;
    for (i, comment) in comments.iter().enumerate().rev() {
        end_after[i] = next_end;
        if comment.directive == Directive::End && starts_line(source, comment.start) {
            next_end = Some(i);
        }
    }
    let mut ranges: Vec<VerbatimRange> = Vec::new();
    for (i, comment) in comments.iter().enumerate() {
        if !starts_line(source, comment.start) {
            continue;
        }
        // The output adds the byte-order mark back, so a raw range must not carry it.
        let mut line_start = line_start_of(source, comment.start);
        if line_start == 0 && source.starts_with('\u{feff}') {
            line_start = '\u{feff}'.len_utf8();
        }
        let comment_end = comment.start + comment.len;
        let end = match comment.directive {
            Directive::Single => {
                // The statement the comment sits above, to its closer when it is a block.
                let stmt = comment.token.ancestors().find(|n| {
                    n.parent().is_some_and(|p| {
                        matches!(
                            p.kind(),
                            L4G_STATEMENT_LIST | L4G_LABEL_BLOCK | L4G_TRANSACTION_BLOCK
                        )
                    })
                });
                match stmt {
                    Some(s) if s.kind() == L4G_LABEL_STATEMENT => {
                        let label = usize::from(s.text_trimmed_range().start());
                        eol_from(
                            shape
                                .label_block_end(label)
                                .unwrap_or_else(|| usize::from(s.text_trimmed_range().end())),
                        )
                    }
                    Some(s) if s.kind() != L4G_STATEMENT_SEPARATOR => {
                        eol_from(usize::from(s.text_trimmed_range().end()))
                    }
                    _ => eol_from(comment_end),
                }
            }
            Directive::Start => {
                let entry_end = entry_starts
                    .get(entry_starts.partition_point(|s| *s <= comment.start))
                    .copied()
                    .unwrap_or(source.len());
                end_after[i]
                    .map(|j| &comments[j])
                    .filter(|end| end.start < entry_end)
                    .map_or_else(
                        || {
                            // Unmatched: it ends with the entry, at the last line end before the next one.
                            let before = eols.partition_point(|e| *e < entry_end);
                            before
                                .checked_sub(1)
                                .map_or(source.len(), |k| eols[k])
                                .max(comment_end)
                        },
                        |end| end.start + end.len,
                    )
            }
            Directive::End => continue,
        };
        // A range inside an earlier one is dropped.
        if ranges.last().is_none_or(|last| line_start >= last.end) {
            ranges.push(VerbatimRange {
                start: line_start,
                end,
                source: VerbatimSource::IgnoreRegion,
            });
        }
    }
    ranges
}
