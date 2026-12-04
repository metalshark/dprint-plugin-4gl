use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gCallWithClause, L4gCallWithClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gCallWithClause;
impl FormatNodeRule<L4gCallWithClause> for FormatL4gCallWithClause {
    fn fmt_fields(&self, node: &L4gCallWithClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gCallWithClauseFields {
            with_token,
            arguments,
        } = node.as_fields();
        write!(f, [with_token.ok().format(), arguments.format()])
    }
}
