//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

use crate::prelude::*;
use biome_l4g_syntax::AnyL4gExpression;
#[derive(Debug, Clone, Default)]
pub(crate) struct FormatAnyL4gExpression;
impl FormatRule<AnyL4gExpression> for FormatAnyL4gExpression {
    type Context = L4gFormatContext;
    fn fmt(&self, node: &AnyL4gExpression, f: &mut L4gFormatter) -> FormatResult<()> {
        match node {
            AnyL4gExpression::L4gBinaryExpression(node) => node.format().fmt(f),
            AnyL4gExpression::L4gBogusExpression(node) => node.format().fmt(f),
            AnyL4gExpression::L4gCallExpression(node) => node.format().fmt(f),
            AnyL4gExpression::L4gClassReference(node) => node.format().fmt(f),
            AnyL4gExpression::L4gDateLiteralExpression(node) => node.format().fmt(f),
            AnyL4gExpression::L4gDynamicFuncExpression(node) => node.format().fmt(f),
            AnyL4gExpression::L4gFieldReference(node) => node.format().fmt(f),
            AnyL4gExpression::L4gFuncExpression(node) => node.format().fmt(f),
            AnyL4gExpression::L4gJavaBridgeCallExpression(node) => node.format().fmt(f),
            AnyL4gExpression::L4gKeyValueExpression(node) => node.format().fmt(f),
            AnyL4gExpression::L4gLabelReference(node) => node.format().fmt(f),
            AnyL4gExpression::L4gMemberExpression(node) => node.format().fmt(f),
            AnyL4gExpression::L4gNameReference(node) => node.format().fmt(f),
            AnyL4gExpression::L4gNewInstanceExpression(node) => node.format().fmt(f),
            AnyL4gExpression::L4gNumberLiteralExpression(node) => node.format().fmt(f),
            AnyL4gExpression::L4gParenthesizedExpression(node) => node.format().fmt(f),
            AnyL4gExpression::L4gRangeExpression(node) => node.format().fmt(f),
            AnyL4gExpression::L4gStringLiteralExpression(node) => node.format().fmt(f),
            AnyL4gExpression::L4gUnaryExpression(node) => node.format().fmt(f),
        }
    }
}
