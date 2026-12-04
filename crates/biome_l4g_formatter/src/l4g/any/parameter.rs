//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gParameter;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gParameter;
impl FormatRule<AnyL4gParameter> for FormatAnyL4gParameter {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gParameter, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gParameter::L4gBogusParameter(node) => node.format().fmt(f),
            AnyL4gParameter::L4gNameBinding(node) => node.format().fmt(f),
        }
    }
}
