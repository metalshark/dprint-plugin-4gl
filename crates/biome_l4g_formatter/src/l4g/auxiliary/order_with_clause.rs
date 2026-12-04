use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gOrderWithClause, L4gOrderWithClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gOrderWithClause;
impl FormatNodeRule<L4gOrderWithClause> for FormatL4gOrderWithClause {
    fn fmt_fields(&self, node: &L4gOrderWithClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gOrderWithClauseFields {
            order_token,
            with_token,
            value,
        } = node.as_fields();
        write!(
            f,
            [
                order_token.ok().format(),
                with_token.ok().format(),
                value.ok().format()
            ]
        )
    }
}
