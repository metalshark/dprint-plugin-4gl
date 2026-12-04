use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gWhenDefaultClause, L4gWhenDefaultClauseFields};

#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gWhenDefaultClause;
impl FormatNodeRule<L4gWhenDefaultClause> for FormatL4gWhenDefaultClause {
    fn fmt_fields(&self, node: &L4gWhenDefaultClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gWhenDefaultClauseFields {
            when_token,
            default_token,
            body,
        } = node.as_fields();
        write!(f, [when_token.format(), default_token.ok().format()])?;
        write!(f, [indent(&body.format())])
    }
}
