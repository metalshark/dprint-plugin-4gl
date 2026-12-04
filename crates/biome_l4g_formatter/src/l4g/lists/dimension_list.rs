use crate::prelude::*;
use biome_l4g_syntax::L4gDimensionList;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gDimensionList;
impl FormatRule<L4gDimensionList> for FormatL4gDimensionList {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &L4gDimensionList, f: &mut L4gFormatter) -> FormatResult<()> {
        f.join().entries(node.iter().formatted()).finish()
    }
}
