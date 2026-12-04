use crate::FormatBogusNodeRule;
use biome_l4g_syntax::L4gBogusParameter;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gBogusParameter;
impl FormatBogusNodeRule<L4gBogusParameter> for FormatL4gBogusParameter {}
