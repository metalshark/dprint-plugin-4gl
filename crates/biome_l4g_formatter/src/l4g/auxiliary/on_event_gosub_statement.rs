use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gOnEventGosubStatement, L4gOnEventGosubStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gOnEventGosubStatement;
impl FormatNodeRule<L4gOnEventGosubStatement> for FormatL4gOnEventGosubStatement {
    fn fmt_fields(
        &self,
        node: &L4gOnEventGosubStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        let L4gOnEventGosubStatementFields {
            scope,
            verb_token,
            event,
            title,
            gosub_token,
            label,
            from,
        } = node.as_fields();
        write!(
            f,
            [
                scope.format(),
                verb_token.ok().format(),
                event.ok().format(),
                title.format(),
                gosub_token.ok().format(),
                label.ok().format(),
                from.format()
            ]
        )
    }
}
