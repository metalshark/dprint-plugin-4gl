//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gNamePart;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gNamePart;
impl FormatRule<AnyL4gNamePart> for FormatAnyL4gNamePart {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gNamePart, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gNamePart::L4gBogusNamePart(node) => node.format().fmt(f),
            AnyL4gNamePart::L4gLiteralName(node) => node.format().fmt(f),
        }
    }
}
