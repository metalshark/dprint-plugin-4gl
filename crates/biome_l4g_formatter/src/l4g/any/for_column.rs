//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gForColumn;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gForColumn;
impl FormatRule<AnyL4gForColumn> for FormatAnyL4gForColumn {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gForColumn, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gForColumn::L4gBogusForColumn(node) => node.format().fmt(f),
            AnyL4gForColumn::L4gForColumn(node) => node.format().fmt(f),
        }
    }
}
