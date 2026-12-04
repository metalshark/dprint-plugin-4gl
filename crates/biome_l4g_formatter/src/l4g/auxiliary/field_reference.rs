use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gFieldReference, L4gFieldReferenceFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gFieldReference;
impl FormatNodeRule<L4gFieldReference> for FormatL4gFieldReference {
    fn fmt_fields(&self, node: &L4gFieldReference, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gFieldReferenceFields { class, field } = node.as_fields();
        write!(f, [class.ok().format(), field.ok().format()])
    }
}
