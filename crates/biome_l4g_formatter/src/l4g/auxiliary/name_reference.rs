use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gNameReference, L4gNameReferenceFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gNameReference;
impl FormatNodeRule<L4gNameReference> for FormatL4gNameReference {
    fn fmt_fields(&self, node: &L4gNameReference, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gNameReferenceFields { value_token } = node.as_fields();
        write!(f, [value_token.ok().format()])
    }
}
