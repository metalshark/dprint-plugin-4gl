//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gStatement;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gStatement;
impl FormatRule<AnyL4gStatement> for FormatAnyL4gStatement {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gStatement, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gStatement::L4gAssignmentStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gBogusStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gCallStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gCaseStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gCommandStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gControlDeclarationStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gDatabaseStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gDeclarationStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gEndStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gExpressionStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gFileColumnsDeclarationStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gFileDeclarationStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gForStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gGosubStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gGotoStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gIfStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gLabelBlock(node) => node.format().fmt(f),
            AnyL4gStatement::L4gLabelStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gLockStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gMaskDeclarationStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gOnErrorStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gOnEventCallStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gOnEventGosubStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gRepeatStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gReturnStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gStatementSeparator(node) => node.format().fmt(f),
            AnyL4gStatement::L4gSubprogStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gTitledStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gTransactionBlock(node) => node.format().fmt(f),
            AnyL4gStatement::L4gTypedDeclarationStatement(node) => node.format().fmt(f),
            AnyL4gStatement::L4gWhileStatement(node) => node.format().fmt(f),
        }
    }
}
