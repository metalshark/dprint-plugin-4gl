use crate::FormatBogusNodeRule;
use biome_l4g_syntax::L4gBogusMaskDeclarator;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gBogusMaskDeclarator;
impl FormatBogusNodeRule<L4gBogusMaskDeclarator> for FormatL4gBogusMaskDeclarator {}
