use crate::emit::write_split;
use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gMaskDeclarationStatement, L4gMaskDeclarationStatementFields};

#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gMaskDeclarationStatement;
impl FormatNodeRule<L4gMaskDeclarationStatement> for FormatL4gMaskDeclarationStatement {
    fn fmt_fields(
        &self,
        node: &L4gMaskDeclarationStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        let L4gMaskDeclarationStatementFields {
            scope,
            mask_token,
            declarators,
        } = node.as_fields();
        // `splitDeclarations`: one line per declarator.
        if write_split(f, node.syntax())? {
            return Ok(());
        }
        write!(
            f,
            [
                scope.format(),
                mask_token.ok().format(),
                declarators.format()
            ]
        )
    }
}
