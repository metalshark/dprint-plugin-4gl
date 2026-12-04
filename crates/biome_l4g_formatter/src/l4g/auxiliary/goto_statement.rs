use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gGotoStatement, L4gGotoStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gGotoStatement;
impl FormatNodeRule<L4gGotoStatement> for FormatL4gGotoStatement {
    fn fmt_fields(&self, node: &L4gGotoStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gGotoStatementFields {
            goto_token,
            label,
            from,
        } = node.as_fields();
        write!(
            f,
            [goto_token.ok().format(), label.ok().format(), from.format()]
        )
    }
}
