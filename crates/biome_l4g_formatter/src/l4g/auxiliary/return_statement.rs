use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gReturnStatement, L4gReturnStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gReturnStatement;
impl FormatNodeRule<L4gReturnStatement> for FormatL4gReturnStatement {
    fn fmt_fields(&self, node: &L4gReturnStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gReturnStatementFields {
            return_token,
            value,
        } = node.as_fields();
        write!(f, [return_token.ok().format(), value.format()])
    }
}
