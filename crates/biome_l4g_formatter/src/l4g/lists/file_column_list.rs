use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::L4gFileColumnList;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gFileColumnList;
impl FormatRule<L4gFileColumnList> for FormatL4gFileColumnList {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &L4gFileColumnList, f: &mut L4gFormatter) -> FormatResult<()> {
        for element in node.elements() {
            write!(f, [element.node().ok().format()])?;
            write!(f, [element.trailing_separator().ok().flatten().format()])?;
        }
        Ok(())
    }
}
