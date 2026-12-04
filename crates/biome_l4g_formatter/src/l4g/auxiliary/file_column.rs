use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gFileColumn, L4gFileColumnFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gFileColumn;
impl FormatNodeRule<L4gFileColumn> for FormatL4gFileColumn {
    fn fmt_fields(&self, node: &L4gFileColumn, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gFileColumnFields { ty, declarator } = node.as_fields();
        write!(f, [ty.ok().format(), declarator.ok().format()])
    }
}
