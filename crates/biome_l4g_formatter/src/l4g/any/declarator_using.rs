//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gDeclaratorUsing;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gDeclaratorUsing;
impl FormatRule<AnyL4gDeclaratorUsing> for FormatAnyL4gDeclaratorUsing {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gDeclaratorUsing, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gDeclaratorUsing::L4gDynamicUsingClause(node) => node.format().fmt(f),
            AnyL4gDeclaratorUsing::L4gUsingClause(node) => node.format().fmt(f),
        }
    }
}
