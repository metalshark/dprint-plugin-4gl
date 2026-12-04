use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gCallStatement, L4gCallStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gCallStatement;
impl FormatNodeRule<L4gCallStatement> for FormatL4gCallStatement {
    fn fmt_fields(&self, node: &L4gCallStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gCallStatementFields {
            call_token,
            name,
            arguments,
            with,
            from,
        } = node.as_fields();
        write!(
            f,
            [
                call_token.ok().format(),
                name.ok().format(),
                arguments.format(),
                with.format(),
                from.format()
            ]
        )
    }
}
