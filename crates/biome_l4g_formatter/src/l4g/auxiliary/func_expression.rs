use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gFuncExpression, L4gFuncExpressionFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gFuncExpression;
impl FormatNodeRule<L4gFuncExpression> for FormatL4gFuncExpression {
    fn fmt_fields(&self, node: &L4gFuncExpression, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gFuncExpressionFields {
            keyword,
            name,
            arguments,
        } = node.as_fields();
        write!(
            f,
            [
                keyword.ok().format(),
                name.ok().format(),
                arguments.format()
            ]
        )
    }
}
