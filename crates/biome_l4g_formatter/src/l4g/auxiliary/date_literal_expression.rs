use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gDateLiteralExpression, L4gDateLiteralExpressionFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gDateLiteralExpression;
impl FormatNodeRule<L4gDateLiteralExpression> for FormatL4gDateLiteralExpression {
    fn fmt_fields(
        &self,
        node: &L4gDateLiteralExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        let L4gDateLiteralExpressionFields { value_token } = node.as_fields();
        write!(f, [value_token.ok().format()])
    }
}
