use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::L4gFileDeclaratorList;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gFileDeclaratorList;
impl FormatRule<L4gFileDeclaratorList> for FormatL4gFileDeclaratorList {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &L4gFileDeclaratorList, f: &mut L4gFormatter) -> FormatResult<()> {
        for element in node.elements() {
            write!(f, [element.node().ok().format()])?;
            write!(f, [element.trailing_separator().ok().flatten().format()])?;
        }
        Ok(())
    }
}
