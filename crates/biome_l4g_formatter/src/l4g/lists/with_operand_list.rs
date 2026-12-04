use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::L4gWithOperandList;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gWithOperandList;
impl FormatRule<L4gWithOperandList> for FormatL4gWithOperandList {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &L4gWithOperandList, f: &mut L4gFormatter) -> FormatResult<()> {
        for element in node.elements() {
            write!(f, [element.node().ok().format()])?;
            write!(f, [element.trailing_separator().ok().flatten().format()])?;
        }
        Ok(())
    }
}
