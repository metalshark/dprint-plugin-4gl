use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gQualifiedName, L4gQualifiedNameFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gQualifiedName;
impl FormatNodeRule<L4gQualifiedName> for FormatL4gQualifiedName {
    fn fmt_fields(&self, node: &L4gQualifiedName, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gQualifiedNameFields { parts } = node.as_fields();
        write!(f, [parts.format()])
    }
}
