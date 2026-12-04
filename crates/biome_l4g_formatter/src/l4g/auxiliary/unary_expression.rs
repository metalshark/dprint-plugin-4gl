use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gUnaryExpression, L4gUnaryExpressionFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gUnaryExpression;
impl FormatNodeRule<L4gUnaryExpression> for FormatL4gUnaryExpression {
    fn fmt_fields(&self, node: &L4gUnaryExpression, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gUnaryExpressionFields { operator, argument } = node.as_fields();
        write!(f, [operator.ok().format(), argument.ok().format()])
    }
}
