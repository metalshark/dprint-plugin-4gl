use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{
    L4gFileColumnsDeclarationStatement, L4gFileColumnsDeclarationStatementFields,
};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gFileColumnsDeclarationStatement;
impl FormatNodeRule<L4gFileColumnsDeclarationStatement>
    for FormatL4gFileColumnsDeclarationStatement
{
    fn fmt_fields(
        &self,
        node: &L4gFileColumnsDeclarationStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        let L4gFileColumnsDeclarationStatementFields {
            scope,
            file_token,
            l_paren_token,
            columns,
            r_paren_token,
            source,
            alias,
        } = node.as_fields();
        write!(
            f,
            [
                scope.ok().format(),
                file_token.ok().format(),
                l_paren_token.ok().format(),
                columns.format(),
                r_paren_token.ok().format(),
                source.format(),
                alias.format()
            ]
        )
    }
}
