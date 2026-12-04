use crate::FormatBogusNodeRule;
use biome_l4g_syntax::L4gBogusNamePart;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gBogusNamePart;
impl FormatBogusNodeRule<L4gBogusNamePart> for FormatL4gBogusNamePart {}
