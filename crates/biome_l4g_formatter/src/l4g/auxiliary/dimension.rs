use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gDimension, L4gDimensionFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gDimension;
impl FormatNodeRule<L4gDimension> for FormatL4gDimension {
    fn fmt_fields(&self, node: &L4gDimension, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gDimensionFields {
            l_paren_token,
            bounds,
            r_paren_token,
        } = node.as_fields();
        write!(
            f,
            [
                l_paren_token.ok().format(),
                bounds.format(),
                r_paren_token.ok().format()
            ]
        )
    }
}
