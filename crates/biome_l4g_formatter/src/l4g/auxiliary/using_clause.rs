use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gUsingClause, L4gUsingClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gUsingClause;
impl FormatNodeRule<L4gUsingClause> for FormatL4gUsingClause {
    fn fmt_fields(&self, node: &L4gUsingClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gUsingClauseFields {
            using_token,
            operands,
        } = node.as_fields();
        write!(f, [using_token.ok().format(), operands.format()])
    }
}
