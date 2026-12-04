use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gWithClause, L4gWithClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gWithClause;
impl FormatNodeRule<L4gWithClause> for FormatL4gWithClause {
    fn fmt_fields(&self, node: &L4gWithClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gWithClauseFields {
            with_token,
            operands,
        } = node.as_fields();
        write!(f, [with_token.ok().format(), operands.format()])
    }
}
