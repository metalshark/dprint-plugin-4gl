use crate::block::is_oneline_if;
use crate::emit::{closer, node_line};
use crate::prelude::*;
use biome_formatter::write;
use biome_l4g_syntax::{L4gIfStatement, L4gIfStatementFields};

/// `If c ... Endif`: the header is the line the list started, the body is one level in, `Elsif` and `Else` start
/// their own lines at the level of the `If`, and so does `Endif`. `If c Then a : b` is one line.
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gIfStatement;
impl FormatNodeRule<L4gIfStatement> for FormatL4gIfStatement {
    fn fmt_fields(&self, node: &L4gIfStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        let L4gIfStatementFields {
            if_token,
            condition,
            then_token,
            body,
            elsif_clauses,
            else_clause,
            endif_token,
        } = node.as_fields();
        if is_oneline_if(node.syntax()) {
            return write!(
                f,
                [
                    if_token.ok().format(),
                    condition.ok().format(),
                    then_token.format(),
                    body.format(),
                    elsif_clauses.format(),
                    else_clause.format(),
                    endif_token.format()
                ]
            );
        }
        write!(
            f,
            [
                if_token.ok().format(),
                condition.ok().format(),
                then_token.format()
            ]
        )?;
        write!(f, [indent(&body.format()), elsif_clauses.format()])?;
        if let Some(clause) = &else_clause {
            node_line(f, clause.syntax(), &mut |f| write!(f, [clause.format()]))?;
        }
        if let Some(token) = &endif_token {
            closer(f, token)?;
        }
        Ok(())
    }
}
