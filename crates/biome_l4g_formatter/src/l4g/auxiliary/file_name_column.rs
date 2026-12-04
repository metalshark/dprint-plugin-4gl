use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gFileNameColumn, L4gFileNameColumnFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gFileNameColumn;
impl FormatNodeRule<L4gFileNameColumn> for FormatL4gFileNameColumn {
    fn fmt_fields(&self, node: &L4gFileNameColumn, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gFileNameColumnFields { name } = node.as_fields();
        write!(f, [name.ok().format()])
    }
}
