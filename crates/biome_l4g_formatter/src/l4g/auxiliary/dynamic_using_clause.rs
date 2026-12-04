use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gDynamicUsingClause, L4gDynamicUsingClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gDynamicUsingClause;
impl FormatNodeRule<L4gDynamicUsingClause> for FormatL4gDynamicUsingClause {
    fn fmt_fields(&self, node: &L4gDynamicUsingClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gDynamicUsingClauseFields {
            using_token,
            eq_token,
            value,
        } = node.as_fields();
        write!(
            f,
            [
                using_token.ok().format(),
                eq_token.ok().format(),
                value.ok().format()
            ]
        )
    }
}
