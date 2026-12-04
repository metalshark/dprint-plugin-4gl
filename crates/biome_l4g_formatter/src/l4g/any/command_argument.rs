//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gCommandArgument;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gCommandArgument;
impl FormatRule<AnyL4gCommandArgument> for FormatAnyL4gCommandArgument {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gCommandArgument, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gCommandArgument::AnyL4gExpression(node) => node.format().fmt(f),
            AnyL4gCommandArgument::L4gCommandClause(node) => node.format().fmt(f),
            AnyL4gCommandArgument::L4gCommandPunctuation(node) => node.format().fmt(f),
        }
    }
}
