use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gEndStatement, L4gEndStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gEndStatement;
impl FormatNodeRule<L4gEndStatement> for FormatL4gEndStatement {
    fn fmt_fields(&self, node: &L4gEndStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gEndStatementFields { end_token, value } = node.as_fields();
        write!(f, [end_token.ok().format(), value.format()])
    }
}
