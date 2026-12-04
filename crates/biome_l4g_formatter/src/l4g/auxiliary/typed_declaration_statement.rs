use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gTypedDeclarationStatement, L4gTypedDeclarationStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gTypedDeclarationStatement;
impl FormatNodeRule<L4gTypedDeclarationStatement> for FormatL4gTypedDeclarationStatement {
    fn fmt_fields(
        &self,
        node: &L4gTypedDeclarationStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        let L4gTypedDeclarationStatementFields { ty, declarators } = node.as_fields();
        write!(f, [ty.ok().format(), declarators.format()])
    }
}
