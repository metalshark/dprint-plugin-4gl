use crate::emit::node_line;
use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::L4gCaseClauseList;

/// The `When` clauses of a `Case`: each starts a line.
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gCaseClauseList;
impl FormatRule<L4gCaseClauseList> for FormatL4gCaseClauseList {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &L4gCaseClauseList, f: &mut L4gFormatter) -> FormatResult<()> {
        for clause in node {
            node_line(f, clause.syntax(), &mut |f| write!(f, [clause.format()]))?;
        }
        Ok(())
    }
}
