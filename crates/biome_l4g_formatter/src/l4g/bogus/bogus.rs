use crate::FormatBogusNodeRule;
use biome_l4g_syntax::L4gBogus;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gBogus;
impl FormatBogusNodeRule<L4gBogus> for FormatL4gBogus {}
