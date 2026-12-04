use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gToClause, L4gToClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gToClause;
impl FormatNodeRule<L4gToClause> for FormatL4gToClause {
    fn fmt_fields(&self, node: &L4gToClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gToClauseFields { to_token, value } = node.as_fields();
        write!(f, [to_token.ok().format(), value.ok().format()])
    }
}
