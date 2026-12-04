//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gWithOperand;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gWithOperand;
impl FormatRule<AnyL4gWithOperand> for FormatAnyL4gWithOperand {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gWithOperand, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gWithOperand::AnyL4gExpression(node) => node.format().fmt(f),
            AnyL4gWithOperand::L4gWithAssignment(node) => node.format().fmt(f),
        }
    }
}
