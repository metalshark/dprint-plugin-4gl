use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gOrderByKeyClause, L4gOrderByKeyClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gOrderByKeyClause;
impl FormatNodeRule<L4gOrderByKeyClause> for FormatL4gOrderByKeyClause {
    fn fmt_fields(&self, node: &L4gOrderByKeyClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gOrderByKeyClauseFields {
            order_token,
            by_token,
            key_word_token,
            name_token,
            arguments,
            eq_token,
            parts,
            direction,
        } = node.as_fields();
        write!(
            f,
            [
                order_token.ok().format(),
                by_token.ok().format(),
                key_word_token.ok().format(),
                name_token.ok().format(),
                arguments.format(),
                eq_token.format(),
                parts.format(),
                direction.format()
            ]
        )
    }
}
