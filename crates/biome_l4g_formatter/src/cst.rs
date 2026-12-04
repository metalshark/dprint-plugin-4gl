//! The rule that formats any node by dispatching to the rule of its kind.

use crate::prelude::*;
use biome_formatter::{FormatOwnedWithRule, FormatRefWithRule, FormatResult};
use biome_l4g_syntax::{L4gSyntaxNode, map_syntax_node};

#[derive(Debug, Copy, Clone, Default)]
pub(crate) struct FormatL4gSyntaxNode;

impl FormatRule<L4gSyntaxNode> for FormatL4gSyntaxNode {
    type Context = L4gFormatContext;

    fn fmt(&self, node: &L4gSyntaxNode, f: &mut L4gFormatter) -> FormatResult<()> {
        map_syntax_node!(node.clone(), node => node.format().fmt(f))
    }
}

impl AsFormat<L4gFormatContext> for L4gSyntaxNode {
    type Format<'a> = FormatRefWithRule<'a, Self, FormatL4gSyntaxNode>;

    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, FormatL4gSyntaxNode)
    }
}

impl IntoFormat<L4gFormatContext> for L4gSyntaxNode {
    type Format = FormatOwnedWithRule<Self, FormatL4gSyntaxNode>;

    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, FormatL4gSyntaxNode)
    }
}
