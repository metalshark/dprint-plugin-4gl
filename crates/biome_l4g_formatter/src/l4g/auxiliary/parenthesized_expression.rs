use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gParenthesizedExpression, L4gParenthesizedExpressionFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gParenthesizedExpression;
impl FormatNodeRule<L4gParenthesizedExpression> for FormatL4gParenthesizedExpression {
    fn fmt_fields(
        &self,
        node: &L4gParenthesizedExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        let L4gParenthesizedExpressionFields {
            l_paren_token,
            expression,
            r_paren_token,
        } = node.as_fields();
        write!(
            f,
            [
                l_paren_token.ok().format(),
                expression.ok().format(),
                r_paren_token.ok().format()
            ]
        )
    }
}
