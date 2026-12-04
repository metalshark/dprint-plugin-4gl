use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gWithAssignment, L4gWithAssignmentFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gWithAssignment;
impl FormatNodeRule<L4gWithAssignment> for FormatL4gWithAssignment {
    fn fmt_fields(&self, node: &L4gWithAssignment, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gWithAssignmentFields {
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
