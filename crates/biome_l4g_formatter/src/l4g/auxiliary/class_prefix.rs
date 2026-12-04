use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gClassPrefix, L4gClassPrefixFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gClassPrefix;
impl FormatNodeRule<L4gClassPrefix> for FormatL4gClassPrefix {
    fn fmt_fields(&self, node: &L4gClassPrefix, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gClassPrefixFields {
            value_token,
            colon_token,
        } = node.as_fields();
        write!(f, [value_token.ok().format(), colon_token.ok().format()])
    }
}
