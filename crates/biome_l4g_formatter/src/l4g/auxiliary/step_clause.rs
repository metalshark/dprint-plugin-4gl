use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gStepClause, L4gStepClauseFields};
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gStepClause;
impl FormatNodeRule<L4gStepClause> for FormatL4gStepClause {
    fn fmt_fields(&self, node: &L4gStepClause, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gStepClauseFields { step_token, value } = node.as_fields();
        write!(f, [step_token.ok().format(), value.ok().format()])
    }
}
