use crate::FormatBogusNodeRule;
use biome_l4g_syntax::L4gBogusFileDeclarator;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gBogusFileDeclarator;
impl FormatBogusNodeRule<L4gBogusFileDeclarator> for FormatL4gBogusFileDeclarator {}
