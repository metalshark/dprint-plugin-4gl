use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gSizeClause, L4gSizeClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gSizeClause;
impl FormatNodeRule<L4gSizeClause> for FormatL4gSizeClause {
    fn fmt_fields(&self, node: &L4gSizeClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gSizeClauseFields {
            l_paren_token,
            size,
            r_paren_token,
        } = node.as_fields();
        write!(
            f,
            [
                l_paren_token.ok().format(),
                size.format(),
                r_paren_token.ok().format()
            ]
        )
    }
}
