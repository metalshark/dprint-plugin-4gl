use crate::emit::node_line;
use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gForStatement, L4gForStatementFields};

#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gForStatement;
impl FormatNodeRule<L4gForStatement> for FormatL4gForStatement {
    fn fmt_fields(&self, node: &L4gForStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gForStatementFields {
            for_token,
            header,
            body,
            next_clause,
        } = node.as_fields();
        write!(
            f,
            [
                for_token.ok().format(),
                header.ok().format(),
                indent(&body.format())
            ]
        )?;
        if let Some(clause) = &next_clause {
            node_line(f, clause.syntax(), &mut |f| write!(f, [clause.format()]))?;
        }
        Ok(())
    }
}
