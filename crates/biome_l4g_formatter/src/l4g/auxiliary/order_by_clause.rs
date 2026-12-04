use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gOrderByClause, L4gOrderByClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gOrderByClause;
impl FormatNodeRule<L4gOrderByClause> for FormatL4gOrderByClause {
    fn fmt_fields(&self, node: &L4gOrderByClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gOrderByClauseFields {
            order_token,
            by_token,
            keys,
            direction,
        } = node.as_fields();
        write!(
            f,
            [
                order_token.ok().format(),
                by_token.ok().format(),
                keys.format(),
                direction.format()
            ]
        )
    }
}
