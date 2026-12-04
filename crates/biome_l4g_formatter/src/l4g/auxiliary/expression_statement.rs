use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gExpressionStatement, L4gExpressionStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gExpressionStatement;
impl FormatNodeRule<L4gExpressionStatement> for FormatL4gExpressionStatement {
    fn fmt_fields(&self, node: &L4gExpressionStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gExpressionStatementFields { expression } = node.as_fields();
        write!(f, [expression.ok().format()])
    }
}
