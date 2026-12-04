use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gControlColumn, L4gControlColumnFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gControlColumn;
impl FormatNodeRule<L4gControlColumn> for FormatL4gControlColumn {
    fn fmt_fields(&self, node: &L4gControlColumn, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gControlColumnFields {
            value,
            using,
            titled,
            separator_token,
        } = node.as_fields();
        write!(
            f,
            [
                value.ok().format(),
                using.format(),
                titled.format(),
                separator_token.format()
            ]
        )
    }
}
