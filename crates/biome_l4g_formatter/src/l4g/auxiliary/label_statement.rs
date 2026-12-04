use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gLabelStatement, L4gLabelStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gLabelStatement;
impl FormatNodeRule<L4gLabelStatement> for FormatL4gLabelStatement {
    fn fmt_fields(&self, node: &L4gLabelStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gLabelStatementFields { label } = node.as_fields();
        write!(f, [label.ok().format()])
    }
}
