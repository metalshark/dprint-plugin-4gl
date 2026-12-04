use crate::block::in_oneline_if;
use crate::comments::mark_token_comments;
use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gStatementSeparator, L4gSyntaxKind::COLON};

/// A line end or a `:`. The separator writes no text: the break that ends a line is written by the line that
/// follows (the printer owns line breaks), and so are the comments on its token, which the line reads from
/// Biome's `Comments` (see `emit::comments_above`).
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gStatementSeparator;

impl FormatNodeRule<L4gStatementSeparator> for FormatL4gStatementSeparator {
    fn fmt_fields(&self, node: &L4gStatementSeparator, f: &mut L4gFormatter) -> FormatResult<()> {
        let Ok(token) = node.value_token() else {
            return Ok(());
        };
        if in_oneline_if(node.syntax()) {
            // `If c Then a : b`: the colon is part of the line.
            if token.kind() == COLON {
                return write!(f, [token.format()]);
            }
            f.state_mut().track_token(&token);
            mark_token_comments(f, &token);
            return Ok(());
        }
        f.state_mut().track_token(&token);
        Ok(())
    }
}
