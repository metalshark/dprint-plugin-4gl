//! Source written as it is: the ranges known before the first node is written (`VerbatimRange`) and the rule for a
//! bogus node.

use crate::context::L4gFormatContext;
use biome_formatter::format_element::tag::VerbatimKind;
use biome_formatter::formatter::Formatter;
use biome_formatter::rowan::FormatElement;
use biome_formatter::rowan::prelude::{Tag, text};
use biome_formatter::trivia::{
    format_leading_comments_from_slice, format_trailing_comments_from_slice,
};
use biome_formatter::{
    Buffer, CstFormatContext, Format, FormatResult, LINE_TERMINATORS, normalize_newlines,
};
use biome_l4g_syntax::L4gSyntaxNode;
use biome_rowan::{Direction, SyntaxElement};

/// Why a source range is written as it is.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum VerbatimSource {
    /// An ignore region: whole lines from an ignore comment to the end of the statement, block or range it covers.
    IgnoreRegion,
    /// A physical line that holds a statement separator `:` and a bogus statement. The text after such a colon may
    /// be prose, so the whole line is kept.
    KeptLine,
}

/// A source range the formatter writes as it is, known before the first node is written. `Facts` holds every one,
/// sorted and without overlaps.
#[derive(Debug, Clone, Copy)]
pub(crate) struct VerbatimRange {
    pub start: usize,
    /// For a kept line, the end of its last token with its trailing trivia.
    pub end: usize,
    pub source: VerbatimSource,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) struct FormatL4gVerbatimNode<'node> {
    node: &'node L4gSyntaxNode,
    kind: VerbatimKind,
}

impl Format<L4gFormatContext> for FormatL4gVerbatimNode<'_> {
    fn fmt(&self, f: &mut Formatter<L4gFormatContext>) -> FormatResult<()> {
        let preserve_outer_trivia = self.node.parent().is_none();

        for element in self.node.descendants_with_tokens(Direction::Next) {
            match element {
                SyntaxElement::Token(token) => f.state_mut().track_token(&token),
                SyntaxElement::Node(node) => {
                    let comments = f.context().comments();
                    comments.mark_suppression_checked(&node);

                    for comment in comments.leading_dangling_trailing_comments(&node) {
                        comment.mark_formatted();
                    }
                }
            }
        }

        // The trimmed range of a node is its range without any of its leading or trailing trivia.
        // Except for nodes that used to be parenthesized, the range than covers the source from the
        // `(` to the `)` (the trimmed range of the parenthesized expression, not the inner expression)
        let verbatim_source_range = if preserve_outer_trivia {
            self.node.text_range_with_trivia()
        } else {
            self.node.text_trimmed_range()
        };

        let verbatim_text_start = if preserve_outer_trivia {
            self.node.text_range_with_trivia().start()
        } else {
            self.node.text_trimmed_range().start()
        };

        f.write_element(FormatElement::Tag(Tag::StartVerbatim(self.kind)))?;

        // Format all leading comments that are outside of the node's source range.
        {
            let comments = f.context().comments().clone();

            let leading_comments = comments.leading_comments(self.node);

            let outside_trimmed_range = leading_comments.partition_point(|comment| {
                comment.piece().text_range().end() <= verbatim_source_range.start()
            });

            let (outside_trimmed_range, in_trimmed_range) =
                leading_comments.split_at(outside_trimmed_range);

            biome_formatter::write!(
                f,
                [format_leading_comments_from_slice(outside_trimmed_range)]
            )?;

            for comment in in_trimmed_range {
                comment.mark_formatted();
            }
        }

        let original_source = if preserve_outer_trivia {
            self.node.text_with_trivia().to_string()
        } else {
            self.node.text_trimmed().to_string()
        };

        text(
            &normalize_newlines(&original_source, LINE_TERMINATORS),
            Some(verbatim_text_start),
        )
        .fmt(f)?;

        for comment in f.context().comments().dangling_comments(self.node) {
            comment.mark_formatted();
        }

        // Format all trailing comments that are outside of the trimmed range.
        {
            let comments = f.context().comments().clone();

            let trailing_comments = comments.trailing_comments(self.node);

            let outside_trimmed_range_start = trailing_comments.partition_point(|comment| {
                comment.piece().text_range().end() <= verbatim_source_range.end()
            });

            let (in_trimmed_range, outside_trimmed_range) =
                trailing_comments.split_at(outside_trimmed_range_start);

            for comment in in_trimmed_range {
                comment.mark_formatted();
            }

            biome_formatter::write!(
                f,
                [format_trailing_comments_from_slice(outside_trimmed_range)]
            )?;
        }

        f.write_element(FormatElement::Tag(Tag::EndVerbatim))
    }
}

/// Formats a bogus node: the source of the node is printed as it is, and the tokens and comments in it are marked
/// as written. This is the only kind of verbatim node this crate writes (the formatter has no
/// `format_verbatim_node`, so there is no node that tracks as [VerbatimKind::Verbatim]).
pub(crate) fn format_bogus_node(node: &L4gSyntaxNode) -> FormatL4gVerbatimNode<'_> {
    FormatL4gVerbatimNode {
        node,
        kind: VerbatimKind::Bogus,
    }
}
