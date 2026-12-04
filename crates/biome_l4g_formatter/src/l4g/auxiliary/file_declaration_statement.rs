use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gFileDeclarationStatement, L4gFileDeclarationStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gFileDeclarationStatement;
impl FormatNodeRule<L4gFileDeclarationStatement> for FormatL4gFileDeclarationStatement {
    fn fmt_fields(
        &self,
        node: &L4gFileDeclarationStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        let L4gFileDeclarationStatementFields {
            scope,
            file_token,
            declarators,
            clauses,
        } = node.as_fields();
        write!(
            f,
            [
                scope.ok().format(),
                file_token.ok().format(),
                declarators.format(),
                clauses.format()
            ]
        )
    }
}
