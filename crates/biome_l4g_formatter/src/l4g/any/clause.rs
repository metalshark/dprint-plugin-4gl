//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gClause;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gClause;
impl FormatRule<AnyL4gClause> for FormatAnyL4gClause {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gClause, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gClause::L4gAsClause(node) => node.format().fmt(f),
            AnyL4gClause::L4gDatabaseKey(node) => node.format().fmt(f),
            AnyL4gClause::L4gFromClause(node) => node.format().fmt(f),
            AnyL4gClause::L4gOrderByClause(node) => node.format().fmt(f),
            AnyL4gClause::L4gOrderByKeyClause(node) => node.format().fmt(f),
            AnyL4gClause::L4gOrderByPartsClause(node) => node.format().fmt(f),
            AnyL4gClause::L4gOrderWithClause(node) => node.format().fmt(f),
            AnyL4gClause::L4gSqlClause(node) => node.format().fmt(f),
            AnyL4gClause::L4gStepClause(node) => node.format().fmt(f),
            AnyL4gClause::L4gToClause(node) => node.format().fmt(f),
            AnyL4gClause::L4gUsingClause(node) => node.format().fmt(f),
            AnyL4gClause::L4gWhereClause(node) => node.format().fmt(f),
            AnyL4gClause::L4gWithClause(node) => node.format().fmt(f),
        }
    }
}
