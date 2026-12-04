use crate::emit::node_line;
use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gRepeatStatement, L4gRepeatStatementFields};

#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gRepeatStatement;
impl FormatNodeRule<L4gRepeatStatement> for FormatL4gRepeatStatement {
    fn fmt_fields(&self, node: &L4gRepeatStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gRepeatStatementFields {
            repeat_token,
            body,
            until_clause,
        } = node.as_fields();
        write!(f, [repeat_token.ok().format(), indent(&body.format())])?;
        if let Some(clause) = &until_clause {
            node_line(f, clause.syntax(), &mut |f| write!(f, [clause.format()]))?;
        }
        Ok(())
    }
}
