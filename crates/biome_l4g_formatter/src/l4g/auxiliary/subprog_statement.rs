use crate::emit::node_line;
use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gSubprogStatement, L4gSubprogStatementFields};

#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gSubprogStatement;
impl FormatNodeRule<L4gSubprogStatement> for FormatL4gSubprogStatement {
    fn fmt_fields(&self, node: &L4gSubprogStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gSubprogStatementFields {
            keyword,
            name,
            parameters,
            body,
            end,
        } = node.as_fields();
        write!(
            f,
            [
                keyword.ok().format(),
                name.ok().format(),
                parameters.format(),
                indent(&body.format())
            ]
        )?;
        if let Some(end) = &end {
            node_line(f, end.syntax(), &mut |f| write!(f, [end.format()]))?;
        }
        Ok(())
    }
}
