//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gFileColumn;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gFileColumn;
impl FormatRule<AnyL4gFileColumn> for FormatAnyL4gFileColumn {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gFileColumn, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gFileColumn::L4gBogusFileColumn(node) => node.format().fmt(f),
            AnyL4gFileColumn::L4gFileColumn(node) => node.format().fmt(f),
            AnyL4gFileColumn::L4gFileNameColumn(node) => node.format().fmt(f),
        }
    }
}
