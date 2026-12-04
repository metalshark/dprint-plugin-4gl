use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gCommandClause, L4gCommandClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gCommandClause;
impl FormatNodeRule<L4gCommandClause> for FormatL4gCommandClause {
    fn fmt_fields(&self, node: &L4gCommandClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gCommandClauseFields { keyword, operands } = node.as_fields();
        write!(f, [keyword.ok().format(), operands.format()])
    }
}
