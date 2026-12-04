//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gFileSource;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gFileSource;
impl FormatRule<AnyL4gFileSource> for FormatAnyL4gFileSource {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gFileSource, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gFileSource::L4gFileSourceClause(node) => node.format().fmt(f),
            AnyL4gFileSource::L4gFileSystemSourceClause(node) => node.format().fmt(f),
        }
    }
}
