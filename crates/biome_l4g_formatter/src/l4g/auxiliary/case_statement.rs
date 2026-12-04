use crate::emit::closer;
use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gCaseStatement, L4gCaseStatementFields};

/// `Case x When a ... Endcase`: the clauses are one level in, and so are their bodies one level further.
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gCaseStatement;
impl FormatNodeRule<L4gCaseStatement> for FormatL4gCaseStatement {
    fn fmt_fields(&self, node: &L4gCaseStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gCaseStatementFields {
            case_token,
            subject,
            body,
            clauses,
            endcase_token,
        } = node.as_fields();
        write!(
            f,
            [
                case_token.ok().format(),
                subject.ok().format(),
                indent(&body.format()),
                indent(&clauses.format())
            ]
        )?;
        if let Some(token) = &endcase_token {
            closer(f, token)?;
        }
        Ok(())
    }
}
