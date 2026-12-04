use crate::FormatBogusNodeRule;
use biome_l4g_syntax::L4gBogusDeclarator;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gBogusDeclarator;
impl FormatBogusNodeRule<L4gBogusDeclarator> for FormatL4gBogusDeclarator {}
