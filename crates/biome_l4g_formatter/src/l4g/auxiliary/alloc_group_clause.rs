use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gAllocGroupClause, L4gAllocGroupClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gAllocGroupClause;
impl FormatNodeRule<L4gAllocGroupClause> for FormatL4gAllocGroupClause {
    fn fmt_fields(&self, node: &L4gAllocGroupClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gAllocGroupClauseFields {
            keyword_token,
            group,
        } = node.as_fields();
        write!(f, [keyword_token.ok().format(), group.ok().format()])
    }
}
