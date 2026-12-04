use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gSqlClause, L4gSqlClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gSqlClause;
impl FormatNodeRule<L4gSqlClause> for FormatL4gSqlClause {
    fn fmt_fields(&self, node: &L4gSqlClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gSqlClauseFields { sql_token, value } = node.as_fields();
        write!(f, [sql_token.ok().format(), value.ok().format()])
    }
}
