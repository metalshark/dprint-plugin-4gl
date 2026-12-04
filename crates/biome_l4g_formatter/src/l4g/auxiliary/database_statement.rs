use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gDatabaseStatement, L4gDatabaseStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gDatabaseStatement;
impl FormatNodeRule<L4gDatabaseStatement> for FormatL4gDatabaseStatement {
    fn fmt_fields(&self, node: &L4gDatabaseStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gDatabaseStatementFields {
            verb,
            targets,
            mode,
            clauses,
        } = node.as_fields();
        write!(
            f,
            [
                verb.ok().format(),
                targets.format(),
                mode.format(),
                clauses.format()
            ]
        )
    }
}
