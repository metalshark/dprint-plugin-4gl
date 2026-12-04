use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gLiteralName, L4gLiteralNameFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gLiteralName;
impl FormatNodeRule<L4gLiteralName> for FormatL4gLiteralName {
    fn fmt_fields(&self, node: &L4gLiteralName, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gLiteralNameFields { value_token } = node.as_fields();
        write!(f, [value_token.ok().format()])
    }
}
