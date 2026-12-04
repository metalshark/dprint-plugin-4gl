use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gDynamicFileName, L4gDynamicFileNameFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gDynamicFileName;
impl FormatNodeRule<L4gDynamicFileName> for FormatL4gDynamicFileName {
    fn fmt_fields(&self, node: &L4gDynamicFileName, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gDynamicFileNameFields { eq_token, value } = node.as_fields();
        write!(f, [eq_token.ok().format(), value.ok().format()])
    }
}
