use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::L4gDimensionBoundList;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gDimensionBoundList;
impl FormatRule<L4gDimensionBoundList> for FormatL4gDimensionBoundList {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &L4gDimensionBoundList, f: &mut L4gFormatter) -> FormatResult<()> {
        for element in node.elements() {
            write!(f, [element.node().ok().format()])?;
            write!(f, [element.trailing_separator().ok().flatten().format()])?;
        }
        Ok(())
    }
}
