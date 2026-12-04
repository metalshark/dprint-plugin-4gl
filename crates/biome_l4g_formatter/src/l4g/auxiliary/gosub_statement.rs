use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gGosubStatement, L4gGosubStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gGosubStatement;
impl FormatNodeRule<L4gGosubStatement> for FormatL4gGosubStatement {
    fn fmt_fields(&self, node: &L4gGosubStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gGosubStatementFields {
            gosub_token,
            label,
            from,
        } = node.as_fields();
        write!(
            f,
            [
                gosub_token.ok().format(),
                label.ok().format(),
                from.format()
            ]
        )
    }
}
