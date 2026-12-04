use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gForKeyHeader, L4gForKeyHeaderFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gForKeyHeader;
impl FormatNodeRule<L4gForKeyHeader> for FormatL4gForKeyHeader {
    fn fmt_fields(&self, node: &L4gForKeyHeader, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gForKeyHeaderFields { key, mode, clauses } = node.as_fields();
        write!(f, [key.format(), mode.format(), clauses.format()])
    }
}
