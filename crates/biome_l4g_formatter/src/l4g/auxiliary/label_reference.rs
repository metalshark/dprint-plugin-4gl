use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gLabelReference, L4gLabelReferenceFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gLabelReference;
impl FormatNodeRule<L4gLabelReference> for FormatL4gLabelReference {
    fn fmt_fields(&self, node: &L4gLabelReference, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gLabelReferenceFields { value_token } = node.as_fields();
        write!(f, [value_token.ok().format()])
    }
}
