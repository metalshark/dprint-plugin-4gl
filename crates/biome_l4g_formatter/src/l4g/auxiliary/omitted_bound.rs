use crate::prelude::*;
use biome_l4g_syntax::L4gOmittedBound;

/// A bound left out between two commas: it holds no token and writes nothing.
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gOmittedBound;
impl FormatNodeRule<L4gOmittedBound> for FormatL4gOmittedBound {
    fn fmt_fields(&self, _node: &L4gOmittedBound, _f: &mut L4gFormatter) -> FormatResult<()> {
        Ok(())
    }
}
