use crate::prelude::*;
use biome_l4g_syntax::L4gCommandArgumentList;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gCommandArgumentList;
impl FormatRule<L4gCommandArgumentList> for FormatL4gCommandArgumentList {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &L4gCommandArgumentList, f: &mut L4gFormatter) -> FormatResult<()> {
        f.join().entries(node.iter().formatted()).finish()
    }
}
