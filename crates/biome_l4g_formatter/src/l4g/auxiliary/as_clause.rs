use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gAsClause, L4gAsClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gAsClause;
impl FormatNodeRule<L4gAsClause> for FormatL4gAsClause {
    fn fmt_fields(&self, node: &L4gAsClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gAsClauseFields { as_token, targets } = node.as_fields();
        write!(f, [as_token.ok().format(), targets.format()])
    }
}
