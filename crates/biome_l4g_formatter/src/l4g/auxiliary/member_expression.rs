use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gMemberExpression, L4gMemberExpressionFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gMemberExpression;
impl FormatNodeRule<L4gMemberExpression> for FormatL4gMemberExpression {
    fn fmt_fields(&self, node: &L4gMemberExpression, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gMemberExpressionFields {
            object,
            dot_token,
            member,
        } = node.as_fields();
        write!(
            f,
            [
                object.ok().format(),
                dot_token.ok().format(),
                member.ok().format()
            ]
        )
    }
}
