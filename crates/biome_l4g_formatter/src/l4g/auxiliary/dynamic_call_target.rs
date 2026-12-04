use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gDynamicCallTarget, L4gDynamicCallTargetFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gDynamicCallTarget;
impl FormatNodeRule<L4gDynamicCallTarget> for FormatL4gDynamicCallTarget {
    fn fmt_fields(&self, node: &L4gDynamicCallTarget, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gDynamicCallTargetFields { eq_token, value } = node.as_fields();
        write!(f, [eq_token.ok().format(), value.ok().format()])
    }
}
