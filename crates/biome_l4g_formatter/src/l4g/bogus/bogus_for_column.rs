use crate::FormatBogusNodeRule;
use biome_l4g_syntax::L4gBogusForColumn;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gBogusForColumn;
impl FormatBogusNodeRule<L4gBogusForColumn> for FormatL4gBogusForColumn {}
