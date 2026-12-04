use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gJavaBridgeCallExpression, L4gJavaBridgeCallExpressionFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gJavaBridgeCallExpression;
impl FormatNodeRule<L4gJavaBridgeCallExpression> for FormatL4gJavaBridgeCallExpression {
    fn fmt_fields(
        &self,
        node: &L4gJavaBridgeCallExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        let L4gJavaBridgeCallExpressionFields {
            keyword_token,
            eq_token,
            target,
            using,
            with_token,
            arguments,
        } = node.as_fields();
        write!(
            f,
            [
                keyword_token.ok().format(),
                eq_token.ok().format(),
                target.ok().format(),
                using.format(),
                with_token.format(),
                arguments.format()
            ]
        )
    }
}
