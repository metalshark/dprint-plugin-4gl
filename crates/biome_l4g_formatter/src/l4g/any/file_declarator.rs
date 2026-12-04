//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gFileDeclarator;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gFileDeclarator;
impl FormatRule<AnyL4gFileDeclarator> for FormatAnyL4gFileDeclarator {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gFileDeclarator, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gFileDeclarator::L4gBogusFileDeclarator(node) => node.format().fmt(f),
            AnyL4gFileDeclarator::L4gFileDeclarator(node) => node.format().fmt(f),
        }
    }
}
