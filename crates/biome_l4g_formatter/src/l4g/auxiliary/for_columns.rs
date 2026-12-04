use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gForColumns, L4gForColumnsFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gForColumns;
impl FormatNodeRule<L4gForColumns> for FormatL4gForColumns {
    fn fmt_fields(&self, node: &L4gForColumns, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gForColumnsFields {
            l_paren_token,
            columns,
            r_paren_token,
        } = node.as_fields();
        write!(
            f,
            [
                l_paren_token.ok().format(),
                columns.format(),
                r_paren_token.ok().format()
            ]
        )
    }
}
