use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gDynamicFuncExpression, L4gDynamicFuncExpressionFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gDynamicFuncExpression;
impl FormatNodeRule<L4gDynamicFuncExpression> for FormatL4gDynamicFuncExpression {
    fn fmt_fields(
        &self,
        node: &L4gDynamicFuncExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        let L4gDynamicFuncExpressionFields {
            keyword,
            eq_token,
            target,
            with_token,
            arguments,
        } = node.as_fields();
        write!(
            f,
            [
                keyword.ok().format(),
                eq_token.ok().format(),
                target.ok().format(),
                with_token.format(),
                arguments.format()
            ]
        )
    }
}
