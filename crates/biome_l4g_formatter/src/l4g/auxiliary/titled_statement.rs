use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gTitledStatement, L4gTitledStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gTitledStatement;
impl FormatNodeRule<L4gTitledStatement> for FormatL4gTitledStatement {
    fn fmt_fields(&self, node: &L4gTitledStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gTitledStatementFields {
            titled_token,
            mask,
            value,
        } = node.as_fields();
        write!(
            f,
            [
                titled_token.ok().format(),
                mask.ok().format(),
                value.ok().format()
            ]
        )
    }
}
