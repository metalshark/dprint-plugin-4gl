use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gControlFolderClause, L4gControlFolderClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gControlFolderClause;
impl FormatNodeRule<L4gControlFolderClause> for FormatL4gControlFolderClause {
    fn fmt_fields(&self, node: &L4gControlFolderClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gControlFolderClauseFields {
            separator_token,
            word,
            mask,
        } = node.as_fields();
        write!(
            f,
            [
                separator_token.format(),
                word.ok().format(),
                mask.ok().format()
            ]
        )
    }
}
