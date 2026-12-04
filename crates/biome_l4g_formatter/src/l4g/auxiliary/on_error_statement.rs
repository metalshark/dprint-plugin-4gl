use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gOnErrorStatement, L4gOnErrorStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gOnErrorStatement;
impl FormatNodeRule<L4gOnErrorStatement> for FormatL4gOnErrorStatement {
    fn fmt_fields(&self, node: &L4gOnErrorStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gOnErrorStatementFields {
            keyword,
            target,
            from,
        } = node.as_fields();
        write!(f, [keyword.ok().format(), target.format(), from.format()])
    }
}
