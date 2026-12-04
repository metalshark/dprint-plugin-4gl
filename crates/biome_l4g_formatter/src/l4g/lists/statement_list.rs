use crate::block::{first_line, in_oneline_if};
use crate::emit::line;
use crate::prelude::*;
use biome_l4g_syntax::{L4gStatementList, L4gSyntaxKind::*};

/// The statements of a script, a block body or a label body, one line each.
///
/// The block that holds the list indents it, and the layout of each line (the blank between the groups of the
/// declarations of a unit, the columns of a run of declarations) is read from the plans of the script, so the list
/// starts each line and writes its statement.
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatL4gStatementList;

impl FormatRule<L4gStatementList> for FormatL4gStatementList {
    type Context = L4gFormatContext;

    fn fmt(&self, node: &L4gStatementList, f: &mut L4gFormatter) -> FormatResult<()> {
        // A comment above the list may hold a suppression directive; the ranges the directive keeps are handled by
        // the line rules, so the request is read as checked.
        f.comments().mark_suppression_checked(node.syntax());
        let inline = in_oneline_if(node.syntax());
        for kid in node.syntax().children() {
            if inline || kid.kind() == L4G_STATEMENT_SEPARATOR {
                kid.format().fmt(f)?;
                continue;
            }
            match first_line(&kid) {
                Some((first, _)) => line(f, &first, &mut |f| kid.format().fmt(f))?,
                None => kid.format().fmt(f)?,
            }
        }
        Ok(())
    }
}
