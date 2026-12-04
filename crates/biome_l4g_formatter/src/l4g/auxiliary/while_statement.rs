use crate::emit::closer;
use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gWhileStatement, L4gWhileStatementFields};

#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gWhileStatement;
impl FormatNodeRule<L4gWhileStatement> for FormatL4gWhileStatement {
    fn fmt_fields(&self, node: &L4gWhileStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gWhileStatementFields {
            while_token,
            condition,
            body,
            wend_token,
        } = node.as_fields();
        write!(
            f,
            [
                while_token.ok().format(),
                condition.ok().format(),
                indent(&body.format())
            ]
        )?;
        if let Some(token) = &wend_token {
            closer(f, token)?;
        }
        Ok(())
    }
}
