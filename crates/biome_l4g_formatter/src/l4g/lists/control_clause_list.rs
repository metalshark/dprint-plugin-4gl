use crate::prelude::*;
use biome_l4g_syntax::L4gControlClauseList;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gControlClauseList;
impl FormatRule<L4gControlClauseList> for FormatL4gControlClauseList {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &L4gControlClauseList, f: &mut L4gFormatter) -> FormatResult<()> {
        f.join().entries(node.iter().formatted()).finish()
    }
}
