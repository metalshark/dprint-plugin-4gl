use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gCommandStatement, L4gCommandStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gCommandStatement;
impl FormatNodeRule<L4gCommandStatement> for FormatL4gCommandStatement {
    fn fmt_fields(&self, node: &L4gCommandStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gCommandStatementFields { verb, arguments } = node.as_fields();
        write!(f, [verb.ok().format(), arguments.format()])
    }
}
