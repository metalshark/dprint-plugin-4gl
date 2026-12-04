use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gControlMaskClause, L4gControlMaskClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gControlMaskClause;
impl FormatNodeRule<L4gControlMaskClause> for FormatL4gControlMaskClause {
    fn fmt_fields(&self, node: &L4gControlMaskClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gControlMaskClauseFields { mask_token, mask } = node.as_fields();
        write!(f, [mask_token.ok().format(), mask.ok().format()])
    }
}
