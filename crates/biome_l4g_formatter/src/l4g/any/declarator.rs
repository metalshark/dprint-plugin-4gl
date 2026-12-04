//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gDeclarator;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gDeclarator;
impl FormatRule<AnyL4gDeclarator> for FormatAnyL4gDeclarator {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gDeclarator, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gDeclarator::L4gBogusDeclarator(node) => node.format().fmt(f),
            AnyL4gDeclarator::L4gDeclarator(node) => node.format().fmt(f),
        }
    }
}
