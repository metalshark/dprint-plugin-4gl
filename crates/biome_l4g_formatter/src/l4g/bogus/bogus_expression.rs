use crate::FormatBogusNodeRule;
use biome_l4g_syntax::L4gBogusExpression;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gBogusExpression;
impl FormatBogusNodeRule<L4gBogusExpression> for FormatL4gBogusExpression {}
