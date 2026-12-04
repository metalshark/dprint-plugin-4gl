use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gFileDeclarator, L4gFileDeclaratorFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gFileDeclarator;
impl FormatNodeRule<L4gFileDeclarator> for FormatL4gFileDeclarator {
    fn fmt_fields(&self, node: &L4gFileDeclarator, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gFileDeclaratorFields { name, alias } = node.as_fields();
        write!(f, [name.format(), alias.format()])
    }
}
