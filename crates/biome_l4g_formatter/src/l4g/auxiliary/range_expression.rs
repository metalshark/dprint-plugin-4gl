use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gRangeExpression, L4gRangeExpressionFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gRangeExpression;
impl FormatNodeRule<L4gRangeExpression> for FormatL4gRangeExpression {
    fn fmt_fields(&self, node: &L4gRangeExpression, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gRangeExpressionFields {
            start,
            dot2_token,
            end,
        } = node.as_fields();
        write!(
            f,
            [start.ok().format(), dot2_token.ok().format(), end.format()]
        )
    }
}
