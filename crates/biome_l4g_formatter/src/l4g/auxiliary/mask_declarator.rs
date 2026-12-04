use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gMaskDeclarator, L4gMaskDeclaratorFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gMaskDeclarator;
impl FormatNodeRule<L4gMaskDeclarator> for FormatL4gMaskDeclarator {
    fn fmt_fields(&self, node: &L4gMaskDeclarator, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gMaskDeclaratorFields {
            eq_token,
            name,
            alias,
        } = node.as_fields();
        write!(f, [eq_token.format(), name.format(), alias.format()])
    }
}
