use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gOrderByPartsClause, L4gOrderByPartsClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gOrderByPartsClause;
impl FormatNodeRule<L4gOrderByPartsClause> for FormatL4gOrderByPartsClause {
    fn fmt_fields(&self, node: &L4gOrderByPartsClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gOrderByPartsClauseFields {
            order_token,
            by_token,
            parts,
        } = node.as_fields();
        write!(
            f,
            [
                order_token.ok().format(),
                by_token.ok().format(),
                parts.format()
            ]
        )
    }
}
