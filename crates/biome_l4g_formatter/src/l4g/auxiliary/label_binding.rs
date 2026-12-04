use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gLabelBinding, L4gLabelBindingFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gLabelBinding;
impl FormatNodeRule<L4gLabelBinding> for FormatL4gLabelBinding {
    fn fmt_fields(&self, node: &L4gLabelBinding, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gLabelBindingFields { value_token } = node.as_fields();
        write!(f, [value_token.ok().format()])
    }
}
