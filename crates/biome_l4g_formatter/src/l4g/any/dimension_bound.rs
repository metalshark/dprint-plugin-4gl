//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gDimensionBound;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gDimensionBound;
impl FormatRule<AnyL4gDimensionBound> for FormatAnyL4gDimensionBound {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gDimensionBound, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gDimensionBound::AnyL4gExpression(node) => node.format().fmt(f),
            AnyL4gDimensionBound::L4gOmittedBound(node) => node.format().fmt(f),
        }
    }
}
