use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gOnEventCallStatement, L4gOnEventCallStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gOnEventCallStatement;
impl FormatNodeRule<L4gOnEventCallStatement> for FormatL4gOnEventCallStatement {
    fn fmt_fields(&self, node: &L4gOnEventCallStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gOnEventCallStatementFields {
            scope,
            verb_token,
            event,
            title,
            call_token,
            name,
            arguments,
            from,
        } = node.as_fields();
        write!(
            f,
            [
                scope.format(),
                verb_token.ok().format(),
                event.ok().format(),
                title.format(),
                call_token.ok().format(),
                name.ok().format(),
                arguments.format(),
                from.format()
            ]
        )
    }
}
