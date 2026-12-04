use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gUntilClause, L4gUntilClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gUntilClause;
impl FormatNodeRule<L4gUntilClause> for FormatL4gUntilClause {
    fn fmt_fields(&self, node: &L4gUntilClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gUntilClauseFields {
            until_token,
            condition,
        } = node.as_fields();
        write!(f, [until_token.ok().format(), condition.ok().format()])
    }
}
