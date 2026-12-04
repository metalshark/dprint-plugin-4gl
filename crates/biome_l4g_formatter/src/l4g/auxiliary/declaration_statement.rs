use crate::emit::write_split;
use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gDeclarationStatement, L4gDeclarationStatementFields};

#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gDeclarationStatement;
impl FormatNodeRule<L4gDeclarationStatement> for FormatL4gDeclarationStatement {
    fn fmt_fields(&self, node: &L4gDeclarationStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gDeclarationStatementFields {
            default_token,
            scope,
            ty,
            declarators,
        } = node.as_fields();
        // `splitDeclarations`: one line per declarator.
        if write_split(f, node.syntax())? {
            return Ok(());
        }
        write!(
            f,
            [
                default_token.format(),
                scope.ok().format(),
                ty.format(),
                declarators.format()
            ]
        )
    }
}
