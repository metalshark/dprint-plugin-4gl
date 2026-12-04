use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gNextClause, L4gNextClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gNextClause;
impl FormatNodeRule<L4gNextClause> for FormatL4gNextClause {
    fn fmt_fields(&self, node: &L4gNextClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gNextClauseFields { next_token, target } = node.as_fields();
        write!(f, [next_token.ok().format(), target.format()])
    }
}
