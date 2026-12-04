use crate::FormatBogusNodeRule;
use biome_l4g_syntax::L4gBogusFileColumn;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gBogusFileColumn;
impl FormatBogusNodeRule<L4gBogusFileColumn> for FormatL4gBogusFileColumn {}
