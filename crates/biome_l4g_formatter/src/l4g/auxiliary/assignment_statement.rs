use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gAssignmentStatement, L4gAssignmentStatementFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gAssignmentStatement;
impl FormatNodeRule<L4gAssignmentStatement> for FormatL4gAssignmentStatement {
    fn fmt_fields(&self, node: &L4gAssignmentStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gAssignmentStatementFields {
            target,
            operator,
            value,
        } = node.as_fields();
        write!(
            f,
            [
                target.ok().format(),
                operator.ok().format(),
                value.ok().format()
            ]
        )
    }
}
