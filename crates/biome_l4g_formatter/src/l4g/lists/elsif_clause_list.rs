use crate::emit::node_line;
use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::L4gElsifClauseList;

/// The `Elsif` clauses of an `If`: each starts a line at the level of the `If`.
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gElsifClauseList;
impl FormatRule<L4gElsifClauseList> for FormatL4gElsifClauseList {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &L4gElsifClauseList, f: &mut L4gFormatter) -> FormatResult<()> {
        for clause in node {
            node_line(f, clause.syntax(), &mut |f| write!(f, [clause.format()]))?;
        }
        Ok(())
    }
}
