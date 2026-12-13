//! Comments: where Biome's `Comments` places each comment (`L4gCommentStyle`), how it is read back for the line rules
//! (`placed_comments`) and how it is written (`FormatL4gLeadingComment`, `FormatL4gTrailingComments`).

use crate::prelude::*;
use biome_formatter::comments::{
    CommentKind, CommentPlacement, CommentStyle, Comments, DecoratedComment, SourceComment,
};
use biome_formatter::formatter::Formatter;
use biome_formatter::{Format, FormatRefWithRule, FormatResult, FormatRule, write};
use biome_l4g_syntax::{L4gLanguage, L4gSyntaxKind, L4gSyntaxNode, L4gSyntaxToken, TextRange};
use biome_rowan::{SyntaxTriviaPieceComments, TextSize};
use std::cell::Cell;

pub type L4gComments = Comments<L4gLanguage>;

/// The comment rule of the formatter context: a comment is one `#` line, written as it is, without trailing white
/// space. Every comment the formatter writes goes through it (see `emit::format_comment`); where the comment goes
/// (above a line, or at its end) is the line rules' decision.
#[derive(Default)]
pub struct FormatL4gLeadingComment;

impl FormatRule<SourceComment<L4gLanguage>> for FormatL4gLeadingComment {
    type Context = L4gFormatContext;

    fn fmt(
        &self,
        comment: &SourceComment<L4gLanguage>,
        f: &mut Formatter<Self::Context>,
    ) -> FormatResult<()> {
        write!(f, [text(&comment_text(comment.piece().text()), None)])
    }
}

/// Writes trailing comments, modelled on Biome's `FormatTrailingComments` (`format_trailing_comments_from_slice`):
/// each comment is written by the comment rule of the context and marked as formatted.
///
/// Where Biome writes one space before a line comment and defers it with a line suffix, the house style of the
/// formatter keeps two spaces before the `#` of a comment that ends a line, and the comment is written in place: a
/// comment ends its line, so nothing follows it before the line break, and the layout reads `Last::comment` to
/// know that nothing more goes on the line.
pub(crate) struct FormatL4gTrailingComments<'a>(pub(crate) &'a [&'a SourceComment<L4gLanguage>]);

impl Format<L4gFormatContext> for FormatL4gTrailingComments<'_> {
    fn fmt(&self, f: &mut Formatter<L4gFormatContext>) -> FormatResult<()> {
        for comment in self.0 {
            f.context_mut().state_mut().last.comment = true;
            write!(
                f,
                [
                    text("  ", None),
                    FormatRefWithRule::new(*comment, FormatL4gLeadingComment)
                ]
            )?;
            comment.mark_formatted();
        }
        Ok(())
    }
}

#[derive(Eq, PartialEq, Clone, Debug, Default)]
pub struct L4gCommentStyle {
    /// The start of the last token whose comments were placed, and where its text starts after the leading trivia.
    /// Finding that start sums the leading trivia, and the comments of one token come one after another, so without
    /// it a token with thousands of comment lines before it would cost a time quadratic in their number.
    trimmed_start: Cell<Option<(TextSize, TextSize)>>,
}

/// The text of one comment as written back: as written, without trailing white space (comment text is never
/// rewritten).
pub(crate) fn comment_text(raw: &str) -> String {
    let body = raw.strip_prefix('#').unwrap_or(raw).trim_end();
    std::format!("#{body}")
}

/// Where a comment hangs, decided from the token whose trivia holds it (`L4gCommentStyle::place_comment`).
///
/// L4G is line oriented, and the end of a line is a token (`EOL`), so Biome's default placement, which reads the
/// nodes around a comment, attaches the comment of an own line to the separator before it and a comment inside a
/// statement to whichever name or operator it touches. The layout needs the line a comment belongs to, so the owner
/// is taken from the token instead, with the rules of Biome's own placements (`biome_js_formatter`,
/// `biome_graphql_formatter`):
///
/// - a comment in the leading trivia of a token is a **leading** comment of the outermost node that starts with
///   that token: the statement, entry or block clause the comment stands above;
/// - a comment in the trailing trivia of a token is a **trailing** comment of the outermost node that ends with
///   that token: the statement the comment ends the line of;
/// - when no node starts (or ends) with the token, as for a block closer such as `Endif`, or a token inside a
///   statement, the comment is **dangling** on the parent of the token (the enclosing block or statement).
///
/// [`placed_comments`] reads the placement back for one side of one token, for the line rules and the line planner.
impl L4gCommentStyle {
    /// The node a comment of `token`'s leading (`leading`) or trailing trivia is placed on, and whether it is a
    /// leading or trailing placement (`true`) rather than a dangling one.
    fn anchor(token: &L4gSyntaxToken, leading: bool) -> Option<(L4gSyntaxNode, bool)> {
        // A node that holds the token starts (ends) with it when the two start (end) at the same offset, trivia
        // included, since the tokens tile the source. That takes one comparison where reading the node's first (last)
        // token, or its trimmed range, walks down the node and costs its depth.
        let edge = if leading {
            token.text_range().start()
        } else {
            token.text_range().end()
        };
        let own = |n: &L4gSyntaxNode| {
            let node_edge = if leading {
                n.text_range_with_trivia().start()
            } else {
                n.text_range_with_trivia().end()
            };
            // The root never owns a comment: a suppression comment on it would keep the whole script as written.
            n.kind() != L4gSyntaxKind::L4G_ROOT && node_edge == edge
        };
        let mut found = None;
        let mut node = token.parent();
        while let Some(n) = node {
            if own(&n) {
                found = Some(n.clone());
                node = n.parent();
            } else {
                break;
            }
        }
        match found {
            Some(n) => Some((n, true)),
            None => token.parent().map(|p| (p, false)),
        }
    }
}

impl CommentStyle for L4gCommentStyle {
    type Language = L4gLanguage;

    fn get_comment_kind(_comment: &SyntaxTriviaPieceComments<Self::Language>) -> CommentKind {
        CommentKind::Line
    }

    fn place_comment(
        &self,
        comment: DecoratedComment<Self::Language>,
    ) -> CommentPlacement<Self::Language> {
        let piece = comment.piece().as_piece();
        let token = piece.token();
        let token_start = token.text_range().start();
        let trimmed_start = match self.trimmed_start.get() {
            Some((start, trimmed)) if start == token_start => trimmed,
            _ => {
                let trimmed = token.text_trimmed_range().start();
                self.trimmed_start.set(Some((token_start, trimmed)));
                trimmed
            }
        };
        let leading = piece.text_range().start() < trimmed_start;
        match Self::anchor(&token, leading) {
            Some((node, true)) if leading => CommentPlacement::leading(node, comment),
            Some((node, true)) => CommentPlacement::trailing(node, comment),
            Some((node, false)) => CommentPlacement::dangling(node, comment),
            None => CommentPlacement::Default(comment),
        }
    }
}

/// The comments in the leading (`leading`) or trailing trivia of `token`, in source order, as placed by
/// [`L4gCommentStyle::place_comment`].
pub(crate) fn placed_comments<'a>(
    comments: &'a L4gComments,
    token: &L4gSyntaxToken,
    leading: bool,
) -> Vec<&'a SourceComment<L4gLanguage>> {
    // Most token sides have no comment. Avoid walking ancestors to find an empty placement.
    let has_comments = if leading {
        token.has_leading_comments()
    } else {
        token.has_trailing_comments()
    };
    if !has_comments {
        return Vec::new();
    }
    let Some((node, own)) = L4gCommentStyle::anchor(token, leading) else {
        return Vec::new();
    };
    let range = if leading {
        TextRange::new(
            token.text_range().start(),
            token.text_trimmed_range().start(),
        )
    } else {
        TextRange::new(token.text_trimmed_range().end(), token.text_range().end())
    };
    let placed = if !own {
        comments.dangling_comments(&node)
    } else if leading {
        comments.leading_comments(&node)
    } else {
        comments.trailing_comments(&node)
    };
    placed
        .iter()
        .filter(|c| range.contains_range(c.piece().text_range()))
        .collect()
}

/// Marks the comments on both sides of `token` as formatted: the text around them was written as it is.
pub(crate) fn mark_token_comments(f: &L4gFormatter, token: &L4gSyntaxToken) {
    let comments = f.comments();
    for leading in [true, false] {
        for comment in placed_comments(comments, token, leading) {
            comment.mark_formatted();
        }
    }
}
