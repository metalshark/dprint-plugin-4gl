use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gAsAliasClause, L4gAsAliasClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gAsAliasClause;
impl FormatNodeRule<L4gAsAliasClause> for FormatL4gAsAliasClause {
    fn fmt_fields(&self, node: &L4gAsAliasClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gAsAliasClauseFields { as_token, alias } = node.as_fields();
        write!(f, [as_token.ok().format(), alias.ok().format()])
    }
}
