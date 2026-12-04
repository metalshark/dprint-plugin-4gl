use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gLabelBlock, L4gLabelBlockFields};

/// A label and the statements that belong to it: the label starts the line the list started, and the body is one
/// level in.
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gLabelBlock;
impl FormatNodeRule<L4gLabelBlock> for FormatL4gLabelBlock {
    fn fmt_fields(&self, node: &L4gLabelBlock, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gLabelBlockFields { label, body } = node.as_fields();
        write!(f, [label.ok().format(), indent(&body.format())])
    }
}
