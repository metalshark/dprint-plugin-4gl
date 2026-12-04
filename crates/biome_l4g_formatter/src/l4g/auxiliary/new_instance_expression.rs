use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gNewInstanceExpression, L4gNewInstanceExpressionFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gNewInstanceExpression;
impl FormatNodeRule<L4gNewInstanceExpression> for FormatL4gNewInstanceExpression {
    fn fmt_fields(
        &self,
        node: &L4gNewInstanceExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        let L4gNewInstanceExpressionFields {
            keyword_token,
            legacy_group,
            class,
            arguments,
            alloc_group,
        } = node.as_fields();
        write!(
            f,
            [
                keyword_token.ok().format(),
                legacy_group.format(),
                class.ok().format(),
                arguments.format(),
                alloc_group.format()
            ]
        )
    }
}
