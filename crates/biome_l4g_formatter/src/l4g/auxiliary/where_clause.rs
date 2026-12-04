use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gWhereClause, L4gWhereClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gWhereClause;
impl FormatNodeRule<L4gWhereClause> for FormatL4gWhereClause {
    fn fmt_fields(&self, node: &L4gWhereClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gWhereClauseFields {
            where_token,
            condition,
        } = node.as_fields();
        write!(f, [where_token.ok().format(), condition.ok().format()])
    }
}
