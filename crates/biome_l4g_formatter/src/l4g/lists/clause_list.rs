use crate::prelude::*;
use biome_l4g_syntax::L4gClauseList;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gClauseList;
impl FormatRule<L4gClauseList> for FormatL4gClauseList {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &L4gClauseList, f: &mut L4gFormatter) -> FormatResult<()> {
        f.join().entries(node.iter().formatted()).finish()
    }
}
