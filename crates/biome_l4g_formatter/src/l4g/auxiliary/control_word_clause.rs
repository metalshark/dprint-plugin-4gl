use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gControlWordClause, L4gControlWordClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gControlWordClause;
impl FormatNodeRule<L4gControlWordClause> for FormatL4gControlWordClause {
    fn fmt_fields(&self, node: &L4gControlWordClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gControlWordClauseFields { word, value } = node.as_fields();
        write!(f, [word.ok().format(), value.ok().format()])
    }
}
