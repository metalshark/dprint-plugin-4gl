use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gSizedClause, L4gSizedClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gSizedClause;
impl FormatNodeRule<L4gSizedClause> for FormatL4gSizedClause {
    fn fmt_fields(&self, node: &L4gSizedClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gSizedClauseFields { sized_token, size } = node.as_fields();
        write!(f, [sized_token.ok().format(), size.ok().format()])
    }
}
