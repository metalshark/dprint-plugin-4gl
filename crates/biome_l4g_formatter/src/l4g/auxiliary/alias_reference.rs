use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gAliasReference, L4gAliasReferenceFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gAliasReference;
impl FormatNodeRule<L4gAliasReference> for FormatL4gAliasReference {
    fn fmt_fields(&self, node: &L4gAliasReference, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gAliasReferenceFields { value_token } = node.as_fields();
        write!(f, [value_token.ok().format()])
    }
}
