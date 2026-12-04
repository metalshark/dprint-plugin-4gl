use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gElsifClause, L4gElsifClauseFields};

#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gElsifClause;
impl FormatNodeRule<L4gElsifClause> for FormatL4gElsifClause {
    fn fmt_fields(&self, node: &L4gElsifClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gElsifClauseFields {
            elsif_token,
            condition,
            then_token,
            body,
        } = node.as_fields();
        write!(
            f,
            [
                elsif_token.ok().format(),
                condition.ok().format(),
                then_token.format()
            ]
        )?;
        write!(f, [indent(&body.format())])
    }
}
