use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gForListHeader, L4gForListHeaderFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gForListHeader;
impl FormatNodeRule<L4gForListHeader> for FormatL4gForListHeader {
    fn fmt_fields(&self, node: &L4gForListHeader, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gForListHeaderFields {
            variable,
            eq_token,
            values,
        } = node.as_fields();
        write!(
            f,
            [
                variable.ok().format(),
                eq_token.ok().format(),
                values.format()
            ]
        )
    }
}
