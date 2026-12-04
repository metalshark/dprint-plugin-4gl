use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gControlWithClause, L4gControlWithClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gControlWithClause;
impl FormatNodeRule<L4gControlWithClause> for FormatL4gControlWithClause {
    fn fmt_fields(&self, node: &L4gControlWithClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gControlWithClauseFields { with_token, value } = node.as_fields();
        write!(f, [with_token.ok().format(), value.ok().format()])
    }
}
