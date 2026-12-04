//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gControlClause;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gControlClause;
impl FormatRule<AnyL4gControlClause> for FormatAnyL4gControlClause {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gControlClause, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gControlClause::L4gAsAliasClause(node) => node.format().fmt(f),
            AnyL4gControlClause::L4gControlBoxClause(node) => node.format().fmt(f),
            AnyL4gControlClause::L4gControlFolderClause(node) => node.format().fmt(f),
            AnyL4gControlClause::L4gControlMaskClause(node) => node.format().fmt(f),
            AnyL4gControlClause::L4gControlWithClause(node) => node.format().fmt(f),
            AnyL4gControlClause::L4gControlWordClause(node) => node.format().fmt(f),
            AnyL4gControlClause::L4gFromClause(node) => node.format().fmt(f),
        }
    }
}
