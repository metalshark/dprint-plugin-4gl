use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gBinaryExpression, L4gBinaryExpressionFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gBinaryExpression;
impl FormatNodeRule<L4gBinaryExpression> for FormatL4gBinaryExpression {
    fn fmt_fields(&self, node: &L4gBinaryExpression, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gBinaryExpressionFields {
            left,
            operator,
            right,
        } = node.as_fields();
        write!(
            f,
            [
                left.ok().format(),
                operator.ok().format(),
                right.ok().format()
            ]
        )
    }
}
