use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gWhenClause, L4gWhenClauseFields};

#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gWhenClause;
impl FormatNodeRule<L4gWhenClause> for FormatL4gWhenClause {
    fn fmt_fields(&self, node: &L4gWhenClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gWhenClauseFields {
            when_token,
            values,
            body,
        } = node.as_fields();
        write!(f, [when_token.ok().format(), values.format()])?;
        write!(f, [indent(&body.format())])
    }
}
