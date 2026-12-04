use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gForSqlHeader, L4gForSqlHeaderFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gForSqlHeader;
impl FormatNodeRule<L4gForSqlHeader> for FormatL4gForSqlHeader {
    fn fmt_fields(&self, node: &L4gForSqlHeader, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gForSqlHeaderFields { columns, clauses } = node.as_fields();
        write!(f, [columns.ok().format(), clauses.format()])
    }
}
