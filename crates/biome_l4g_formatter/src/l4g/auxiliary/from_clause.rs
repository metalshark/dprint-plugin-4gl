use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gFromClause, L4gFromClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gFromClause;
impl FormatNodeRule<L4gFromClause> for FormatL4gFromClause {
    fn fmt_fields(&self, node: &L4gFromClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gFromClauseFields {
            from_token,
            eq_token,
            value,
        } = node.as_fields();
        write!(
            f,
            [
                from_token.ok().format(),
                eq_token.format(),
                value.ok().format()
            ]
        )
    }
}
