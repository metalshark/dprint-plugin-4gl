use crate::FormatBogusNodeRule;
use biome_l4g_syntax::L4gBogusStatement;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gBogusStatement;
impl FormatBogusNodeRule<L4gBogusStatement> for FormatL4gBogusStatement {}
