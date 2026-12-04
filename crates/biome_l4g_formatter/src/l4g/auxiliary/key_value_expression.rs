use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gKeyValueExpression, L4gKeyValueExpressionFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gKeyValueExpression;
impl FormatNodeRule<L4gKeyValueExpression> for FormatL4gKeyValueExpression {
    fn fmt_fields(&self, node: &L4gKeyValueExpression, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gKeyValueExpressionFields { items } = node.as_fields();
        write!(f, [items.format()])
    }
}
