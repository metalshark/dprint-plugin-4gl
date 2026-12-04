use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gLockStatement, L4gLockStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gLockStatement;
impl FormatNodeRule<L4gLockStatement> for FormatL4gLockStatement {
    fn fmt_fields(&self, node: &L4gLockStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gLockStatementFields {
            verb,
            targets,
            eq_token,
            value,
            clauses,
        } = node.as_fields();
        write!(
            f,
            [
                verb.ok().format(),
                targets.format(),
                eq_token.format(),
                value.format(),
                clauses.format()
            ]
        )
    }
}
