use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gNameBinding, L4gNameBindingFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gNameBinding;
impl FormatNodeRule<L4gNameBinding> for FormatL4gNameBinding {
    fn fmt_fields(&self, node: &L4gNameBinding, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gNameBindingFields { value_token } = node.as_fields();
        write!(f, [value_token.ok().format()])
    }
}
