//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gFileName;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gFileName;
impl FormatRule<AnyL4gFileName> for FormatAnyL4gFileName {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gFileName, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gFileName::L4gDynamicFileName(node) => node.format().fmt(f),
            AnyL4gFileName::L4gLiteralName(node) => node.format().fmt(f),
            AnyL4gFileName::L4gQualifiedName(node) => node.format().fmt(f),
            AnyL4gFileName::L4gStringLiteralExpression(node) => node.format().fmt(f),
        }
    }
}
