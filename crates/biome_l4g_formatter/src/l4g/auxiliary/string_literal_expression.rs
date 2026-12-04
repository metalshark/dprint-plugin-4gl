use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gStringLiteralExpression, L4gStringLiteralExpressionFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gStringLiteralExpression;
impl FormatNodeRule<L4gStringLiteralExpression> for FormatL4gStringLiteralExpression {
    fn fmt_fields(
        &self,
        node: &L4gStringLiteralExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        let L4gStringLiteralExpressionFields { value_token } = node.as_fields();
        write!(f, [value_token.ok().format()])
    }
}
