//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gCallTarget;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gCallTarget;
impl FormatRule<AnyL4gCallTarget> for FormatAnyL4gCallTarget {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gCallTarget, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gCallTarget::L4gDynamicCallTarget(node) => node.format().fmt(f),
            AnyL4gCallTarget::L4gNameReference(node) => node.format().fmt(f),
        }
    }
}
