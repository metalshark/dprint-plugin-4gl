use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gElseClause, L4gElseClauseFields};

#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gElseClause;
impl FormatNodeRule<L4gElseClause> for FormatL4gElseClause {
    fn fmt_fields(&self, node: &L4gElseClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gElseClauseFields { else_token, body } = node.as_fields();
        write!(f, [else_token.ok().format()])?;
        write!(f, [indent(&body.format())])
    }
}
