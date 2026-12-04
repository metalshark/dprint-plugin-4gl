use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gControlBoxClause, L4gControlBoxClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gControlBoxClause;
impl FormatNodeRule<L4gControlBoxClause> for FormatL4gControlBoxClause {
    fn fmt_fields(&self, node: &L4gControlBoxClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gControlBoxClauseFields {
            word,
            alias,
            source,
            columns,
        } = node.as_fields();
        write!(
            f,
            [
                word.ok().format(),
                alias.ok().format(),
                source.ok().format(),
                columns.format()
            ]
        )
    }
}
