use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gForColumn, L4gForColumnFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gForColumn;
impl FormatNodeRule<L4gForColumn> for FormatL4gForColumn {
    fn fmt_fields(&self, node: &L4gForColumn, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gForColumnFields { ty, declarator } = node.as_fields();
        write!(f, [ty.ok().format(), declarator.ok().format()])
    }
}
