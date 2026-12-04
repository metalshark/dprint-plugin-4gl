use crate::prelude::*;
use biome_l4g_syntax::L4gControlColumnList;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gControlColumnList;
impl FormatRule<L4gControlColumnList> for FormatL4gControlColumnList {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &L4gControlColumnList, f: &mut L4gFormatter) -> FormatResult<()> {
        f.join().entries(node.iter().formatted()).finish()
    }
}
