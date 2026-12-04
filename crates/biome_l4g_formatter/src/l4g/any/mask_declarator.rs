//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gMaskDeclarator;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gMaskDeclarator;
impl FormatRule<AnyL4gMaskDeclarator> for FormatAnyL4gMaskDeclarator {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gMaskDeclarator, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gMaskDeclarator::L4gBogusMaskDeclarator(node) => node.format().fmt(f),
            AnyL4gMaskDeclarator::L4gMaskDeclarator(node) => node.format().fmt(f),
        }
    }
}
