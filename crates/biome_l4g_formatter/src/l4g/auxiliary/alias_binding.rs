use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gAliasBinding, L4gAliasBindingFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gAliasBinding;
impl FormatNodeRule<L4gAliasBinding> for FormatL4gAliasBinding {
    fn fmt_fields(&self, node: &L4gAliasBinding, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gAliasBindingFields {
            l_brack_token,
            prefix,
            name,
            r_brack_token,
        } = node.as_fields();
        write!(
            f,
            [
                l_brack_token.ok().format(),
                prefix.format(),
                name.format(),
                r_brack_token.ok().format()
            ]
        )
    }
}
