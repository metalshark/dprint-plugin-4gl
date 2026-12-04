use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gOrderKeyPart, L4gOrderKeyPartFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gOrderKeyPart;
impl FormatNodeRule<L4gOrderKeyPart> for FormatL4gOrderKeyPart {
    fn fmt_fields(&self, node: &L4gOrderKeyPart, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gOrderKeyPartFields { value, direction } = node.as_fields();
        write!(f, [value.ok().format(), direction.format()])
    }
}
