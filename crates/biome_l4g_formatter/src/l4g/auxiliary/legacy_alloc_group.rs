use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gLegacyAllocGroup, L4gLegacyAllocGroupFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gLegacyAllocGroup;
impl FormatNodeRule<L4gLegacyAllocGroup> for FormatL4gLegacyAllocGroup {
    fn fmt_fields(&self, node: &L4gLegacyAllocGroup, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gLegacyAllocGroupFields {
            eq_token,
            group,
            comma_token,
        } = node.as_fields();
        write!(
            f,
            [
                eq_token.ok().format(),
                group.ok().format(),
                comma_token.ok().format()
            ]
        )
    }
}
