//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gForHeader;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gForHeader;
impl FormatRule<AnyL4gForHeader> for FormatAnyL4gForHeader {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gForHeader, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gForHeader::L4gForIndexHeader(node) => node.format().fmt(f),
            AnyL4gForHeader::L4gForKeyHeader(node) => node.format().fmt(f),
            AnyL4gForHeader::L4gForListHeader(node) => node.format().fmt(f),
            AnyL4gForHeader::L4gForSqlHeader(node) => node.format().fmt(f),
        }
    }
}
