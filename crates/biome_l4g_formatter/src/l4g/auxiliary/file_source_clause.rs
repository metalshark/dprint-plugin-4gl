use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gFileSourceClause, L4gFileSourceClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gFileSourceClause;
impl FormatNodeRule<L4gFileSourceClause> for FormatL4gFileSourceClause {
    fn fmt_fields(&self, node: &L4gFileSourceClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gFileSourceClauseFields {
            from_token,
            variable_token,
            variables,
        } = node.as_fields();
        write!(
            f,
            [
                from_token.ok().format(),
                variable_token.ok().format(),
                variables.format()
            ]
        )
    }
}
