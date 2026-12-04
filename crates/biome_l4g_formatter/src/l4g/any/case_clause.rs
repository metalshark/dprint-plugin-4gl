//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gCaseClause;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gCaseClause;
impl FormatRule<AnyL4gCaseClause> for FormatAnyL4gCaseClause {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gCaseClause, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gCaseClause::L4gWhenClause(node) => node.format().fmt(f),
            AnyL4gCaseClause::L4gWhenDefaultClause(node) => node.format().fmt(f),
        }
    }
}
