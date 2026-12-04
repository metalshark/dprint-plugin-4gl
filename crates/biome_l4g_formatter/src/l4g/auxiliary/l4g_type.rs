use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gType, L4gTypeFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gType;
impl FormatNodeRule<L4gType> for FormatL4gType {
    fn fmt_fields(&self, node: &L4gType, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gTypeFields { value_token } = node.as_fields();
        write!(f, [value_token.ok().format()])
    }
}
