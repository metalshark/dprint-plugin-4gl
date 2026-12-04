use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gNumberLiteralExpression, L4gNumberLiteralExpressionFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gNumberLiteralExpression;
impl FormatNodeRule<L4gNumberLiteralExpression> for FormatL4gNumberLiteralExpression {
    fn fmt_fields(
        &self,
        node: &L4gNumberLiteralExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        let L4gNumberLiteralExpressionFields { value_token } = node.as_fields();
        write!(f, [value_token.ok().format()])
    }
}
