use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gCallExpression, L4gCallExpressionFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gCallExpression;
impl FormatNodeRule<L4gCallExpression> for FormatL4gCallExpression {
    fn fmt_fields(&self, node: &L4gCallExpression, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gCallExpressionFields { callee, arguments } = node.as_fields();
        write!(f, [callee.ok().format(), arguments.ok().format()])
    }
}
