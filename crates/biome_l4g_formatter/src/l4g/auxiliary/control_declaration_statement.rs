use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gControlDeclarationStatement, L4gControlDeclarationStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gControlDeclarationStatement;
impl FormatNodeRule<L4gControlDeclarationStatement> for FormatL4gControlDeclarationStatement {
    fn fmt_fields(
        &self,
        node: &L4gControlDeclarationStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        let L4gControlDeclarationStatementFields {
            default_token,
            scope,
            control,
            title,
            clauses,
        } = node.as_fields();
        write!(
            f,
            [
                default_token.format(),
                scope.ok().format(),
                control.ok().format(),
                title.format(),
                clauses.format()
            ]
        )
    }
}
