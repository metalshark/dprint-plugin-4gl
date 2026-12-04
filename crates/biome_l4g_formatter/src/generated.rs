//! This is a generated file. Don't modify it by hand! Run 'cargo run -p xtask_codegen -- formatter' to re-generate the file.

#![allow(clippy::use_self)]
#![expect(clippy::default_constructed_unit_structs)]
use crate::{
    AsFormat, FormatBogusNodeRule, FormatNodeRule, IntoFormat, L4gFormatContext, L4gFormatter,
};
use biome_formatter::{FormatOwnedWithRule, FormatRefWithRule, FormatResult, FormatRule};
impl FormatRule<biome_l4g_syntax::L4gAliasBinding>
    for crate::l4g::auxiliary::alias_binding::FormatL4gAliasBinding
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gAliasBinding,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gAliasBinding>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gAliasBinding {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gAliasBinding,
        crate::l4g::auxiliary::alias_binding::FormatL4gAliasBinding,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::alias_binding::FormatL4gAliasBinding::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gAliasBinding {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gAliasBinding,
        crate::l4g::auxiliary::alias_binding::FormatL4gAliasBinding,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::alias_binding::FormatL4gAliasBinding::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gAliasReference>
    for crate::l4g::auxiliary::alias_reference::FormatL4gAliasReference
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gAliasReference,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gAliasReference>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gAliasReference {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gAliasReference,
        crate::l4g::auxiliary::alias_reference::FormatL4gAliasReference,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::alias_reference::FormatL4gAliasReference::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gAliasReference {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gAliasReference,
        crate::l4g::auxiliary::alias_reference::FormatL4gAliasReference,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::alias_reference::FormatL4gAliasReference::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gAllocGroupClause>
    for crate::l4g::auxiliary::alloc_group_clause::FormatL4gAllocGroupClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gAllocGroupClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gAllocGroupClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gAllocGroupClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gAllocGroupClause,
        crate::l4g::auxiliary::alloc_group_clause::FormatL4gAllocGroupClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::alloc_group_clause::FormatL4gAllocGroupClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gAllocGroupClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gAllocGroupClause,
        crate::l4g::auxiliary::alloc_group_clause::FormatL4gAllocGroupClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::alloc_group_clause::FormatL4gAllocGroupClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gArguments>
    for crate::l4g::auxiliary::arguments::FormatL4gArguments
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(&self, node: &biome_l4g_syntax::L4gArguments, f: &mut L4gFormatter) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gArguments>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gArguments {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gArguments,
        crate::l4g::auxiliary::arguments::FormatL4gArguments,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::arguments::FormatL4gArguments::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gArguments {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gArguments,
        crate::l4g::auxiliary::arguments::FormatL4gArguments,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::arguments::FormatL4gArguments::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gAsAliasClause>
    for crate::l4g::auxiliary::as_alias_clause::FormatL4gAsAliasClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gAsAliasClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gAsAliasClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gAsAliasClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gAsAliasClause,
        crate::l4g::auxiliary::as_alias_clause::FormatL4gAsAliasClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::as_alias_clause::FormatL4gAsAliasClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gAsAliasClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gAsAliasClause,
        crate::l4g::auxiliary::as_alias_clause::FormatL4gAsAliasClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::as_alias_clause::FormatL4gAsAliasClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gAsClause>
    for crate::l4g::auxiliary::as_clause::FormatL4gAsClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(&self, node: &biome_l4g_syntax::L4gAsClause, f: &mut L4gFormatter) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gAsClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gAsClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gAsClause,
        crate::l4g::auxiliary::as_clause::FormatL4gAsClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::as_clause::FormatL4gAsClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gAsClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gAsClause,
        crate::l4g::auxiliary::as_clause::FormatL4gAsClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::as_clause::FormatL4gAsClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gAssignmentStatement>
    for crate::l4g::auxiliary::assignment_statement::FormatL4gAssignmentStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gAssignmentStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gAssignmentStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gAssignmentStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gAssignmentStatement,
        crate::l4g::auxiliary::assignment_statement::FormatL4gAssignmentStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::assignment_statement::FormatL4gAssignmentStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gAssignmentStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gAssignmentStatement,
        crate::l4g::auxiliary::assignment_statement::FormatL4gAssignmentStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::assignment_statement::FormatL4gAssignmentStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gBinaryExpression>
    for crate::l4g::auxiliary::binary_expression::FormatL4gBinaryExpression
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gBinaryExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gBinaryExpression>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gBinaryExpression {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gBinaryExpression,
        crate::l4g::auxiliary::binary_expression::FormatL4gBinaryExpression,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::binary_expression::FormatL4gBinaryExpression::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gBinaryExpression {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gBinaryExpression,
        crate::l4g::auxiliary::binary_expression::FormatL4gBinaryExpression,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::binary_expression::FormatL4gBinaryExpression::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gCallExpression>
    for crate::l4g::auxiliary::call_expression::FormatL4gCallExpression
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gCallExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gCallExpression>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gCallExpression {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gCallExpression,
        crate::l4g::auxiliary::call_expression::FormatL4gCallExpression,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::call_expression::FormatL4gCallExpression::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gCallExpression {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gCallExpression,
        crate::l4g::auxiliary::call_expression::FormatL4gCallExpression,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::call_expression::FormatL4gCallExpression::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gCallStatement>
    for crate::l4g::auxiliary::call_statement::FormatL4gCallStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gCallStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gCallStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gCallStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gCallStatement,
        crate::l4g::auxiliary::call_statement::FormatL4gCallStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::call_statement::FormatL4gCallStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gCallStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gCallStatement,
        crate::l4g::auxiliary::call_statement::FormatL4gCallStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::call_statement::FormatL4gCallStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gCallWithClause>
    for crate::l4g::auxiliary::call_with_clause::FormatL4gCallWithClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gCallWithClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gCallWithClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gCallWithClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gCallWithClause,
        crate::l4g::auxiliary::call_with_clause::FormatL4gCallWithClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::call_with_clause::FormatL4gCallWithClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gCallWithClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gCallWithClause,
        crate::l4g::auxiliary::call_with_clause::FormatL4gCallWithClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::call_with_clause::FormatL4gCallWithClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gCaseStatement>
    for crate::l4g::auxiliary::case_statement::FormatL4gCaseStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gCaseStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gCaseStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gCaseStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gCaseStatement,
        crate::l4g::auxiliary::case_statement::FormatL4gCaseStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::case_statement::FormatL4gCaseStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gCaseStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gCaseStatement,
        crate::l4g::auxiliary::case_statement::FormatL4gCaseStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::case_statement::FormatL4gCaseStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gClassPrefix>
    for crate::l4g::auxiliary::class_prefix::FormatL4gClassPrefix
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gClassPrefix,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gClassPrefix>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gClassPrefix {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gClassPrefix,
        crate::l4g::auxiliary::class_prefix::FormatL4gClassPrefix,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::class_prefix::FormatL4gClassPrefix::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gClassPrefix {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gClassPrefix,
        crate::l4g::auxiliary::class_prefix::FormatL4gClassPrefix,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::class_prefix::FormatL4gClassPrefix::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gClassReference>
    for crate::l4g::auxiliary::class_reference::FormatL4gClassReference
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gClassReference,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gClassReference>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gClassReference {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gClassReference,
        crate::l4g::auxiliary::class_reference::FormatL4gClassReference,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::class_reference::FormatL4gClassReference::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gClassReference {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gClassReference,
        crate::l4g::auxiliary::class_reference::FormatL4gClassReference,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::class_reference::FormatL4gClassReference::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gCommandClause>
    for crate::l4g::auxiliary::command_clause::FormatL4gCommandClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gCommandClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gCommandClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gCommandClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gCommandClause,
        crate::l4g::auxiliary::command_clause::FormatL4gCommandClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::command_clause::FormatL4gCommandClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gCommandClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gCommandClause,
        crate::l4g::auxiliary::command_clause::FormatL4gCommandClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::command_clause::FormatL4gCommandClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gCommandPunctuation>
    for crate::l4g::auxiliary::command_punctuation::FormatL4gCommandPunctuation
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gCommandPunctuation,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gCommandPunctuation>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gCommandPunctuation {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gCommandPunctuation,
        crate::l4g::auxiliary::command_punctuation::FormatL4gCommandPunctuation,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::command_punctuation::FormatL4gCommandPunctuation::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gCommandPunctuation {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gCommandPunctuation,
        crate::l4g::auxiliary::command_punctuation::FormatL4gCommandPunctuation,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::command_punctuation::FormatL4gCommandPunctuation::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gCommandStatement>
    for crate::l4g::auxiliary::command_statement::FormatL4gCommandStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gCommandStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gCommandStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gCommandStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gCommandStatement,
        crate::l4g::auxiliary::command_statement::FormatL4gCommandStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::command_statement::FormatL4gCommandStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gCommandStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gCommandStatement,
        crate::l4g::auxiliary::command_statement::FormatL4gCommandStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::command_statement::FormatL4gCommandStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gControlBoxClause>
    for crate::l4g::auxiliary::control_box_clause::FormatL4gControlBoxClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gControlBoxClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gControlBoxClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlBoxClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gControlBoxClause,
        crate::l4g::auxiliary::control_box_clause::FormatL4gControlBoxClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::control_box_clause::FormatL4gControlBoxClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlBoxClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gControlBoxClause,
        crate::l4g::auxiliary::control_box_clause::FormatL4gControlBoxClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::control_box_clause::FormatL4gControlBoxClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gControlColumn>
    for crate::l4g::auxiliary::control_column::FormatL4gControlColumn
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gControlColumn,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gControlColumn>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlColumn {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gControlColumn,
        crate::l4g::auxiliary::control_column::FormatL4gControlColumn,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::control_column::FormatL4gControlColumn::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlColumn {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gControlColumn,
        crate::l4g::auxiliary::control_column::FormatL4gControlColumn,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::control_column::FormatL4gControlColumn::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gControlColumnUsing>
    for crate::l4g::auxiliary::control_column_using::FormatL4gControlColumnUsing
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gControlColumnUsing,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gControlColumnUsing>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlColumnUsing {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gControlColumnUsing,
        crate::l4g::auxiliary::control_column_using::FormatL4gControlColumnUsing,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::control_column_using::FormatL4gControlColumnUsing::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlColumnUsing {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gControlColumnUsing,
        crate::l4g::auxiliary::control_column_using::FormatL4gControlColumnUsing,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::control_column_using::FormatL4gControlColumnUsing::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gControlDeclarationStatement>
    for crate::l4g::auxiliary::control_declaration_statement::FormatL4gControlDeclarationStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gControlDeclarationStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gControlDeclarationStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlDeclarationStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gControlDeclarationStatement,
        crate::l4g::auxiliary::control_declaration_statement::FormatL4gControlDeclarationStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule :: new (self , crate :: l4g :: auxiliary :: control_declaration_statement :: FormatL4gControlDeclarationStatement :: default ())
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlDeclarationStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gControlDeclarationStatement,
        crate::l4g::auxiliary::control_declaration_statement::FormatL4gControlDeclarationStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule :: new (self , crate :: l4g :: auxiliary :: control_declaration_statement :: FormatL4gControlDeclarationStatement :: default ())
    }
}
impl FormatRule<biome_l4g_syntax::L4gControlFolderClause>
    for crate::l4g::auxiliary::control_folder_clause::FormatL4gControlFolderClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gControlFolderClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gControlFolderClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlFolderClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gControlFolderClause,
        crate::l4g::auxiliary::control_folder_clause::FormatL4gControlFolderClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::control_folder_clause::FormatL4gControlFolderClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlFolderClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gControlFolderClause,
        crate::l4g::auxiliary::control_folder_clause::FormatL4gControlFolderClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::control_folder_clause::FormatL4gControlFolderClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gControlMaskClause>
    for crate::l4g::auxiliary::control_mask_clause::FormatL4gControlMaskClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gControlMaskClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gControlMaskClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlMaskClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gControlMaskClause,
        crate::l4g::auxiliary::control_mask_clause::FormatL4gControlMaskClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::control_mask_clause::FormatL4gControlMaskClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlMaskClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gControlMaskClause,
        crate::l4g::auxiliary::control_mask_clause::FormatL4gControlMaskClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::control_mask_clause::FormatL4gControlMaskClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gControlWithClause>
    for crate::l4g::auxiliary::control_with_clause::FormatL4gControlWithClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gControlWithClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gControlWithClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlWithClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gControlWithClause,
        crate::l4g::auxiliary::control_with_clause::FormatL4gControlWithClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::control_with_clause::FormatL4gControlWithClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlWithClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gControlWithClause,
        crate::l4g::auxiliary::control_with_clause::FormatL4gControlWithClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::control_with_clause::FormatL4gControlWithClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gControlWordClause>
    for crate::l4g::auxiliary::control_word_clause::FormatL4gControlWordClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gControlWordClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gControlWordClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlWordClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gControlWordClause,
        crate::l4g::auxiliary::control_word_clause::FormatL4gControlWordClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::control_word_clause::FormatL4gControlWordClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlWordClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gControlWordClause,
        crate::l4g::auxiliary::control_word_clause::FormatL4gControlWordClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::control_word_clause::FormatL4gControlWordClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gDatabaseKey>
    for crate::l4g::auxiliary::database_key::FormatL4gDatabaseKey
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gDatabaseKey,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gDatabaseKey>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gDatabaseKey {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gDatabaseKey,
        crate::l4g::auxiliary::database_key::FormatL4gDatabaseKey,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::database_key::FormatL4gDatabaseKey::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gDatabaseKey {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gDatabaseKey,
        crate::l4g::auxiliary::database_key::FormatL4gDatabaseKey,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::database_key::FormatL4gDatabaseKey::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gDatabaseStatement>
    for crate::l4g::auxiliary::database_statement::FormatL4gDatabaseStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gDatabaseStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gDatabaseStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gDatabaseStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gDatabaseStatement,
        crate::l4g::auxiliary::database_statement::FormatL4gDatabaseStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::database_statement::FormatL4gDatabaseStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gDatabaseStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gDatabaseStatement,
        crate::l4g::auxiliary::database_statement::FormatL4gDatabaseStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::database_statement::FormatL4gDatabaseStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gDateLiteralExpression>
    for crate::l4g::auxiliary::date_literal_expression::FormatL4gDateLiteralExpression
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gDateLiteralExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gDateLiteralExpression>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gDateLiteralExpression {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gDateLiteralExpression,
        crate::l4g::auxiliary::date_literal_expression::FormatL4gDateLiteralExpression,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::date_literal_expression::FormatL4gDateLiteralExpression::default(
            ),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gDateLiteralExpression {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gDateLiteralExpression,
        crate::l4g::auxiliary::date_literal_expression::FormatL4gDateLiteralExpression,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::date_literal_expression::FormatL4gDateLiteralExpression::default(
            ),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gDeclarationStatement>
    for crate::l4g::auxiliary::declaration_statement::FormatL4gDeclarationStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gDeclarationStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gDeclarationStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gDeclarationStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gDeclarationStatement,
        crate::l4g::auxiliary::declaration_statement::FormatL4gDeclarationStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::declaration_statement::FormatL4gDeclarationStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gDeclarationStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gDeclarationStatement,
        crate::l4g::auxiliary::declaration_statement::FormatL4gDeclarationStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::declaration_statement::FormatL4gDeclarationStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gDeclarator>
    for crate::l4g::auxiliary::declarator::FormatL4gDeclarator
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gDeclarator,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gDeclarator>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gDeclarator {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gDeclarator,
        crate::l4g::auxiliary::declarator::FormatL4gDeclarator,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::declarator::FormatL4gDeclarator::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gDeclarator {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gDeclarator,
        crate::l4g::auxiliary::declarator::FormatL4gDeclarator,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::declarator::FormatL4gDeclarator::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gDimension>
    for crate::l4g::auxiliary::dimension::FormatL4gDimension
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(&self, node: &biome_l4g_syntax::L4gDimension, f: &mut L4gFormatter) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gDimension>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gDimension {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gDimension,
        crate::l4g::auxiliary::dimension::FormatL4gDimension,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::dimension::FormatL4gDimension::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gDimension {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gDimension,
        crate::l4g::auxiliary::dimension::FormatL4gDimension,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::dimension::FormatL4gDimension::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gDynamicCallTarget>
    for crate::l4g::auxiliary::dynamic_call_target::FormatL4gDynamicCallTarget
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gDynamicCallTarget,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gDynamicCallTarget>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gDynamicCallTarget {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gDynamicCallTarget,
        crate::l4g::auxiliary::dynamic_call_target::FormatL4gDynamicCallTarget,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::dynamic_call_target::FormatL4gDynamicCallTarget::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gDynamicCallTarget {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gDynamicCallTarget,
        crate::l4g::auxiliary::dynamic_call_target::FormatL4gDynamicCallTarget,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::dynamic_call_target::FormatL4gDynamicCallTarget::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gDynamicFileName>
    for crate::l4g::auxiliary::dynamic_file_name::FormatL4gDynamicFileName
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gDynamicFileName,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gDynamicFileName>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gDynamicFileName {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gDynamicFileName,
        crate::l4g::auxiliary::dynamic_file_name::FormatL4gDynamicFileName,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::dynamic_file_name::FormatL4gDynamicFileName::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gDynamicFileName {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gDynamicFileName,
        crate::l4g::auxiliary::dynamic_file_name::FormatL4gDynamicFileName,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::dynamic_file_name::FormatL4gDynamicFileName::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gDynamicFuncExpression>
    for crate::l4g::auxiliary::dynamic_func_expression::FormatL4gDynamicFuncExpression
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gDynamicFuncExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gDynamicFuncExpression>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gDynamicFuncExpression {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gDynamicFuncExpression,
        crate::l4g::auxiliary::dynamic_func_expression::FormatL4gDynamicFuncExpression,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::dynamic_func_expression::FormatL4gDynamicFuncExpression::default(
            ),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gDynamicFuncExpression {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gDynamicFuncExpression,
        crate::l4g::auxiliary::dynamic_func_expression::FormatL4gDynamicFuncExpression,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::dynamic_func_expression::FormatL4gDynamicFuncExpression::default(
            ),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gDynamicUsingClause>
    for crate::l4g::auxiliary::dynamic_using_clause::FormatL4gDynamicUsingClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gDynamicUsingClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gDynamicUsingClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gDynamicUsingClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gDynamicUsingClause,
        crate::l4g::auxiliary::dynamic_using_clause::FormatL4gDynamicUsingClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::dynamic_using_clause::FormatL4gDynamicUsingClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gDynamicUsingClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gDynamicUsingClause,
        crate::l4g::auxiliary::dynamic_using_clause::FormatL4gDynamicUsingClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::dynamic_using_clause::FormatL4gDynamicUsingClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gElseClause>
    for crate::l4g::auxiliary::else_clause::FormatL4gElseClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gElseClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gElseClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gElseClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gElseClause,
        crate::l4g::auxiliary::else_clause::FormatL4gElseClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::else_clause::FormatL4gElseClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gElseClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gElseClause,
        crate::l4g::auxiliary::else_clause::FormatL4gElseClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::else_clause::FormatL4gElseClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gElsifClause>
    for crate::l4g::auxiliary::elsif_clause::FormatL4gElsifClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gElsifClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gElsifClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gElsifClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gElsifClause,
        crate::l4g::auxiliary::elsif_clause::FormatL4gElsifClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::elsif_clause::FormatL4gElsifClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gElsifClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gElsifClause,
        crate::l4g::auxiliary::elsif_clause::FormatL4gElsifClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::elsif_clause::FormatL4gElsifClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gEndStatement>
    for crate::l4g::auxiliary::end_statement::FormatL4gEndStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gEndStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gEndStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gEndStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gEndStatement,
        crate::l4g::auxiliary::end_statement::FormatL4gEndStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::end_statement::FormatL4gEndStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gEndStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gEndStatement,
        crate::l4g::auxiliary::end_statement::FormatL4gEndStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::end_statement::FormatL4gEndStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gExpressionStatement>
    for crate::l4g::auxiliary::expression_statement::FormatL4gExpressionStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gExpressionStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gExpressionStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gExpressionStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gExpressionStatement,
        crate::l4g::auxiliary::expression_statement::FormatL4gExpressionStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::expression_statement::FormatL4gExpressionStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gExpressionStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gExpressionStatement,
        crate::l4g::auxiliary::expression_statement::FormatL4gExpressionStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::expression_statement::FormatL4gExpressionStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gFieldReference>
    for crate::l4g::auxiliary::field_reference::FormatL4gFieldReference
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gFieldReference,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gFieldReference>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gFieldReference {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gFieldReference,
        crate::l4g::auxiliary::field_reference::FormatL4gFieldReference,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::field_reference::FormatL4gFieldReference::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gFieldReference {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gFieldReference,
        crate::l4g::auxiliary::field_reference::FormatL4gFieldReference,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::field_reference::FormatL4gFieldReference::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gFileColumn>
    for crate::l4g::auxiliary::file_column::FormatL4gFileColumn
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gFileColumn,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gFileColumn>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileColumn {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gFileColumn,
        crate::l4g::auxiliary::file_column::FormatL4gFileColumn,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::file_column::FormatL4gFileColumn::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileColumn {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gFileColumn,
        crate::l4g::auxiliary::file_column::FormatL4gFileColumn,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::file_column::FormatL4gFileColumn::default(),
        )
    }
}
impl FormatRule < biome_l4g_syntax :: L4gFileColumnsDeclarationStatement > for crate :: l4g :: auxiliary :: file_columns_declaration_statement :: FormatL4gFileColumnsDeclarationStatement { type Context = L4gFormatContext ; # [inline (always)] fn fmt (& self , node : & biome_l4g_syntax :: L4gFileColumnsDeclarationStatement , f : & mut L4gFormatter) -> FormatResult < () > { FormatNodeRule :: < biome_l4g_syntax :: L4gFileColumnsDeclarationStatement > :: fmt (self , node , f) } }
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileColumnsDeclarationStatement {
    type Format < 'a > = FormatRefWithRule < 'a , biome_l4g_syntax :: L4gFileColumnsDeclarationStatement , crate :: l4g :: auxiliary :: file_columns_declaration_statement :: FormatL4gFileColumnsDeclarationStatement > ;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule :: new (self , crate :: l4g :: auxiliary :: file_columns_declaration_statement :: FormatL4gFileColumnsDeclarationStatement :: default ())
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileColumnsDeclarationStatement {
    type Format = FormatOwnedWithRule < biome_l4g_syntax :: L4gFileColumnsDeclarationStatement , crate :: l4g :: auxiliary :: file_columns_declaration_statement :: FormatL4gFileColumnsDeclarationStatement > ;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule :: new (self , crate :: l4g :: auxiliary :: file_columns_declaration_statement :: FormatL4gFileColumnsDeclarationStatement :: default ())
    }
}
impl FormatRule<biome_l4g_syntax::L4gFileDeclarationStatement>
    for crate::l4g::auxiliary::file_declaration_statement::FormatL4gFileDeclarationStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gFileDeclarationStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gFileDeclarationStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileDeclarationStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gFileDeclarationStatement,
        crate::l4g::auxiliary::file_declaration_statement::FormatL4gFileDeclarationStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule :: new (self , crate :: l4g :: auxiliary :: file_declaration_statement :: FormatL4gFileDeclarationStatement :: default ())
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileDeclarationStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gFileDeclarationStatement,
        crate::l4g::auxiliary::file_declaration_statement::FormatL4gFileDeclarationStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule :: new (self , crate :: l4g :: auxiliary :: file_declaration_statement :: FormatL4gFileDeclarationStatement :: default ())
    }
}
impl FormatRule<biome_l4g_syntax::L4gFileDeclarator>
    for crate::l4g::auxiliary::file_declarator::FormatL4gFileDeclarator
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gFileDeclarator,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gFileDeclarator>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileDeclarator {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gFileDeclarator,
        crate::l4g::auxiliary::file_declarator::FormatL4gFileDeclarator,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::file_declarator::FormatL4gFileDeclarator::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileDeclarator {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gFileDeclarator,
        crate::l4g::auxiliary::file_declarator::FormatL4gFileDeclarator,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::file_declarator::FormatL4gFileDeclarator::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gFileNameColumn>
    for crate::l4g::auxiliary::file_name_column::FormatL4gFileNameColumn
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gFileNameColumn,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gFileNameColumn>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileNameColumn {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gFileNameColumn,
        crate::l4g::auxiliary::file_name_column::FormatL4gFileNameColumn,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::file_name_column::FormatL4gFileNameColumn::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileNameColumn {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gFileNameColumn,
        crate::l4g::auxiliary::file_name_column::FormatL4gFileNameColumn,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::file_name_column::FormatL4gFileNameColumn::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gFileSourceClause>
    for crate::l4g::auxiliary::file_source_clause::FormatL4gFileSourceClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gFileSourceClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gFileSourceClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileSourceClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gFileSourceClause,
        crate::l4g::auxiliary::file_source_clause::FormatL4gFileSourceClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::file_source_clause::FormatL4gFileSourceClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileSourceClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gFileSourceClause,
        crate::l4g::auxiliary::file_source_clause::FormatL4gFileSourceClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::file_source_clause::FormatL4gFileSourceClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gFileSystemSourceClause>
    for crate::l4g::auxiliary::file_system_source_clause::FormatL4gFileSystemSourceClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gFileSystemSourceClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gFileSystemSourceClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileSystemSourceClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gFileSystemSourceClause,
        crate::l4g::auxiliary::file_system_source_clause::FormatL4gFileSystemSourceClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule :: new (self , crate :: l4g :: auxiliary :: file_system_source_clause :: FormatL4gFileSystemSourceClause :: default ())
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileSystemSourceClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gFileSystemSourceClause,
        crate::l4g::auxiliary::file_system_source_clause::FormatL4gFileSystemSourceClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule :: new (self , crate :: l4g :: auxiliary :: file_system_source_clause :: FormatL4gFileSystemSourceClause :: default ())
    }
}
impl FormatRule<biome_l4g_syntax::L4gForColumn>
    for crate::l4g::auxiliary::for_column::FormatL4gForColumn
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(&self, node: &biome_l4g_syntax::L4gForColumn, f: &mut L4gFormatter) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gForColumn>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gForColumn {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gForColumn,
        crate::l4g::auxiliary::for_column::FormatL4gForColumn,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::for_column::FormatL4gForColumn::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gForColumn {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gForColumn,
        crate::l4g::auxiliary::for_column::FormatL4gForColumn,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::for_column::FormatL4gForColumn::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gForColumns>
    for crate::l4g::auxiliary::for_columns::FormatL4gForColumns
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gForColumns,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gForColumns>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gForColumns {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gForColumns,
        crate::l4g::auxiliary::for_columns::FormatL4gForColumns,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::for_columns::FormatL4gForColumns::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gForColumns {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gForColumns,
        crate::l4g::auxiliary::for_columns::FormatL4gForColumns,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::for_columns::FormatL4gForColumns::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gForIndexHeader>
    for crate::l4g::auxiliary::for_index_header::FormatL4gForIndexHeader
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gForIndexHeader,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gForIndexHeader>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gForIndexHeader {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gForIndexHeader,
        crate::l4g::auxiliary::for_index_header::FormatL4gForIndexHeader,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::for_index_header::FormatL4gForIndexHeader::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gForIndexHeader {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gForIndexHeader,
        crate::l4g::auxiliary::for_index_header::FormatL4gForIndexHeader,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::for_index_header::FormatL4gForIndexHeader::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gForKeyHeader>
    for crate::l4g::auxiliary::for_key_header::FormatL4gForKeyHeader
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gForKeyHeader,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gForKeyHeader>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gForKeyHeader {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gForKeyHeader,
        crate::l4g::auxiliary::for_key_header::FormatL4gForKeyHeader,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::for_key_header::FormatL4gForKeyHeader::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gForKeyHeader {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gForKeyHeader,
        crate::l4g::auxiliary::for_key_header::FormatL4gForKeyHeader,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::for_key_header::FormatL4gForKeyHeader::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gForListHeader>
    for crate::l4g::auxiliary::for_list_header::FormatL4gForListHeader
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gForListHeader,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gForListHeader>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gForListHeader {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gForListHeader,
        crate::l4g::auxiliary::for_list_header::FormatL4gForListHeader,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::for_list_header::FormatL4gForListHeader::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gForListHeader {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gForListHeader,
        crate::l4g::auxiliary::for_list_header::FormatL4gForListHeader,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::for_list_header::FormatL4gForListHeader::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gForSqlHeader>
    for crate::l4g::auxiliary::for_sql_header::FormatL4gForSqlHeader
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gForSqlHeader,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gForSqlHeader>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gForSqlHeader {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gForSqlHeader,
        crate::l4g::auxiliary::for_sql_header::FormatL4gForSqlHeader,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::for_sql_header::FormatL4gForSqlHeader::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gForSqlHeader {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gForSqlHeader,
        crate::l4g::auxiliary::for_sql_header::FormatL4gForSqlHeader,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::for_sql_header::FormatL4gForSqlHeader::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gForStatement>
    for crate::l4g::auxiliary::for_statement::FormatL4gForStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gForStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gForStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gForStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gForStatement,
        crate::l4g::auxiliary::for_statement::FormatL4gForStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::for_statement::FormatL4gForStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gForStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gForStatement,
        crate::l4g::auxiliary::for_statement::FormatL4gForStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::for_statement::FormatL4gForStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gFromClause>
    for crate::l4g::auxiliary::from_clause::FormatL4gFromClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gFromClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gFromClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gFromClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gFromClause,
        crate::l4g::auxiliary::from_clause::FormatL4gFromClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::from_clause::FormatL4gFromClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gFromClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gFromClause,
        crate::l4g::auxiliary::from_clause::FormatL4gFromClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::from_clause::FormatL4gFromClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gFuncExpression>
    for crate::l4g::auxiliary::func_expression::FormatL4gFuncExpression
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gFuncExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gFuncExpression>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gFuncExpression {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gFuncExpression,
        crate::l4g::auxiliary::func_expression::FormatL4gFuncExpression,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::func_expression::FormatL4gFuncExpression::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gFuncExpression {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gFuncExpression,
        crate::l4g::auxiliary::func_expression::FormatL4gFuncExpression,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::func_expression::FormatL4gFuncExpression::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gGosubStatement>
    for crate::l4g::auxiliary::gosub_statement::FormatL4gGosubStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gGosubStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gGosubStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gGosubStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gGosubStatement,
        crate::l4g::auxiliary::gosub_statement::FormatL4gGosubStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::gosub_statement::FormatL4gGosubStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gGosubStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gGosubStatement,
        crate::l4g::auxiliary::gosub_statement::FormatL4gGosubStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::gosub_statement::FormatL4gGosubStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gGotoStatement>
    for crate::l4g::auxiliary::goto_statement::FormatL4gGotoStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gGotoStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gGotoStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gGotoStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gGotoStatement,
        crate::l4g::auxiliary::goto_statement::FormatL4gGotoStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::goto_statement::FormatL4gGotoStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gGotoStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gGotoStatement,
        crate::l4g::auxiliary::goto_statement::FormatL4gGotoStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::goto_statement::FormatL4gGotoStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gHandlerTitle>
    for crate::l4g::auxiliary::handler_title::FormatL4gHandlerTitle
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gHandlerTitle,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gHandlerTitle>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gHandlerTitle {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gHandlerTitle,
        crate::l4g::auxiliary::handler_title::FormatL4gHandlerTitle,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::handler_title::FormatL4gHandlerTitle::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gHandlerTitle {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gHandlerTitle,
        crate::l4g::auxiliary::handler_title::FormatL4gHandlerTitle,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::handler_title::FormatL4gHandlerTitle::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gIfStatement>
    for crate::l4g::auxiliary::if_statement::FormatL4gIfStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gIfStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gIfStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gIfStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gIfStatement,
        crate::l4g::auxiliary::if_statement::FormatL4gIfStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::if_statement::FormatL4gIfStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gIfStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gIfStatement,
        crate::l4g::auxiliary::if_statement::FormatL4gIfStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::if_statement::FormatL4gIfStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gJavaBridgeCallExpression>
    for crate::l4g::auxiliary::java_bridge_call_expression::FormatL4gJavaBridgeCallExpression
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gJavaBridgeCallExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gJavaBridgeCallExpression>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gJavaBridgeCallExpression {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gJavaBridgeCallExpression,
        crate::l4g::auxiliary::java_bridge_call_expression::FormatL4gJavaBridgeCallExpression,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule :: new (self , crate :: l4g :: auxiliary :: java_bridge_call_expression :: FormatL4gJavaBridgeCallExpression :: default ())
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gJavaBridgeCallExpression {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gJavaBridgeCallExpression,
        crate::l4g::auxiliary::java_bridge_call_expression::FormatL4gJavaBridgeCallExpression,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule :: new (self , crate :: l4g :: auxiliary :: java_bridge_call_expression :: FormatL4gJavaBridgeCallExpression :: default ())
    }
}
impl FormatRule<biome_l4g_syntax::L4gKeyValueExpression>
    for crate::l4g::auxiliary::key_value_expression::FormatL4gKeyValueExpression
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gKeyValueExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gKeyValueExpression>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gKeyValueExpression {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gKeyValueExpression,
        crate::l4g::auxiliary::key_value_expression::FormatL4gKeyValueExpression,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::key_value_expression::FormatL4gKeyValueExpression::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gKeyValueExpression {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gKeyValueExpression,
        crate::l4g::auxiliary::key_value_expression::FormatL4gKeyValueExpression,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::key_value_expression::FormatL4gKeyValueExpression::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gLabelBinding>
    for crate::l4g::auxiliary::label_binding::FormatL4gLabelBinding
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gLabelBinding,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gLabelBinding>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gLabelBinding {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gLabelBinding,
        crate::l4g::auxiliary::label_binding::FormatL4gLabelBinding,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::label_binding::FormatL4gLabelBinding::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gLabelBinding {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gLabelBinding,
        crate::l4g::auxiliary::label_binding::FormatL4gLabelBinding,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::label_binding::FormatL4gLabelBinding::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gLabelBlock>
    for crate::l4g::auxiliary::label_block::FormatL4gLabelBlock
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gLabelBlock,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gLabelBlock>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gLabelBlock {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gLabelBlock,
        crate::l4g::auxiliary::label_block::FormatL4gLabelBlock,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::label_block::FormatL4gLabelBlock::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gLabelBlock {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gLabelBlock,
        crate::l4g::auxiliary::label_block::FormatL4gLabelBlock,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::label_block::FormatL4gLabelBlock::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gLabelReference>
    for crate::l4g::auxiliary::label_reference::FormatL4gLabelReference
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gLabelReference,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gLabelReference>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gLabelReference {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gLabelReference,
        crate::l4g::auxiliary::label_reference::FormatL4gLabelReference,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::label_reference::FormatL4gLabelReference::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gLabelReference {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gLabelReference,
        crate::l4g::auxiliary::label_reference::FormatL4gLabelReference,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::label_reference::FormatL4gLabelReference::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gLabelStatement>
    for crate::l4g::auxiliary::label_statement::FormatL4gLabelStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gLabelStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gLabelStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gLabelStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gLabelStatement,
        crate::l4g::auxiliary::label_statement::FormatL4gLabelStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::label_statement::FormatL4gLabelStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gLabelStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gLabelStatement,
        crate::l4g::auxiliary::label_statement::FormatL4gLabelStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::label_statement::FormatL4gLabelStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gLegacyAllocGroup>
    for crate::l4g::auxiliary::legacy_alloc_group::FormatL4gLegacyAllocGroup
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gLegacyAllocGroup,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gLegacyAllocGroup>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gLegacyAllocGroup {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gLegacyAllocGroup,
        crate::l4g::auxiliary::legacy_alloc_group::FormatL4gLegacyAllocGroup,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::legacy_alloc_group::FormatL4gLegacyAllocGroup::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gLegacyAllocGroup {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gLegacyAllocGroup,
        crate::l4g::auxiliary::legacy_alloc_group::FormatL4gLegacyAllocGroup,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::legacy_alloc_group::FormatL4gLegacyAllocGroup::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gLiteralName>
    for crate::l4g::auxiliary::literal_name::FormatL4gLiteralName
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gLiteralName,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gLiteralName>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gLiteralName {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gLiteralName,
        crate::l4g::auxiliary::literal_name::FormatL4gLiteralName,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::literal_name::FormatL4gLiteralName::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gLiteralName {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gLiteralName,
        crate::l4g::auxiliary::literal_name::FormatL4gLiteralName,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::literal_name::FormatL4gLiteralName::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gLockStatement>
    for crate::l4g::auxiliary::lock_statement::FormatL4gLockStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gLockStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gLockStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gLockStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gLockStatement,
        crate::l4g::auxiliary::lock_statement::FormatL4gLockStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::lock_statement::FormatL4gLockStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gLockStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gLockStatement,
        crate::l4g::auxiliary::lock_statement::FormatL4gLockStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::lock_statement::FormatL4gLockStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gMaskDeclarationStatement>
    for crate::l4g::auxiliary::mask_declaration_statement::FormatL4gMaskDeclarationStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gMaskDeclarationStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gMaskDeclarationStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gMaskDeclarationStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gMaskDeclarationStatement,
        crate::l4g::auxiliary::mask_declaration_statement::FormatL4gMaskDeclarationStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule :: new (self , crate :: l4g :: auxiliary :: mask_declaration_statement :: FormatL4gMaskDeclarationStatement :: default ())
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gMaskDeclarationStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gMaskDeclarationStatement,
        crate::l4g::auxiliary::mask_declaration_statement::FormatL4gMaskDeclarationStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule :: new (self , crate :: l4g :: auxiliary :: mask_declaration_statement :: FormatL4gMaskDeclarationStatement :: default ())
    }
}
impl FormatRule<biome_l4g_syntax::L4gMaskDeclarator>
    for crate::l4g::auxiliary::mask_declarator::FormatL4gMaskDeclarator
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gMaskDeclarator,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gMaskDeclarator>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gMaskDeclarator {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gMaskDeclarator,
        crate::l4g::auxiliary::mask_declarator::FormatL4gMaskDeclarator,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::mask_declarator::FormatL4gMaskDeclarator::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gMaskDeclarator {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gMaskDeclarator,
        crate::l4g::auxiliary::mask_declarator::FormatL4gMaskDeclarator,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::mask_declarator::FormatL4gMaskDeclarator::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gMemberExpression>
    for crate::l4g::auxiliary::member_expression::FormatL4gMemberExpression
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gMemberExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gMemberExpression>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gMemberExpression {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gMemberExpression,
        crate::l4g::auxiliary::member_expression::FormatL4gMemberExpression,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::member_expression::FormatL4gMemberExpression::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gMemberExpression {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gMemberExpression,
        crate::l4g::auxiliary::member_expression::FormatL4gMemberExpression,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::member_expression::FormatL4gMemberExpression::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gNameBinding>
    for crate::l4g::auxiliary::name_binding::FormatL4gNameBinding
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gNameBinding,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gNameBinding>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gNameBinding {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gNameBinding,
        crate::l4g::auxiliary::name_binding::FormatL4gNameBinding,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::name_binding::FormatL4gNameBinding::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gNameBinding {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gNameBinding,
        crate::l4g::auxiliary::name_binding::FormatL4gNameBinding,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::name_binding::FormatL4gNameBinding::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gNameReference>
    for crate::l4g::auxiliary::name_reference::FormatL4gNameReference
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gNameReference,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gNameReference>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gNameReference {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gNameReference,
        crate::l4g::auxiliary::name_reference::FormatL4gNameReference,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::name_reference::FormatL4gNameReference::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gNameReference {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gNameReference,
        crate::l4g::auxiliary::name_reference::FormatL4gNameReference,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::name_reference::FormatL4gNameReference::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gNewInstanceExpression>
    for crate::l4g::auxiliary::new_instance_expression::FormatL4gNewInstanceExpression
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gNewInstanceExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gNewInstanceExpression>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gNewInstanceExpression {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gNewInstanceExpression,
        crate::l4g::auxiliary::new_instance_expression::FormatL4gNewInstanceExpression,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::new_instance_expression::FormatL4gNewInstanceExpression::default(
            ),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gNewInstanceExpression {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gNewInstanceExpression,
        crate::l4g::auxiliary::new_instance_expression::FormatL4gNewInstanceExpression,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::new_instance_expression::FormatL4gNewInstanceExpression::default(
            ),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gNextClause>
    for crate::l4g::auxiliary::next_clause::FormatL4gNextClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gNextClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gNextClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gNextClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gNextClause,
        crate::l4g::auxiliary::next_clause::FormatL4gNextClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::next_clause::FormatL4gNextClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gNextClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gNextClause,
        crate::l4g::auxiliary::next_clause::FormatL4gNextClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::next_clause::FormatL4gNextClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gNumberLiteralExpression>
    for crate::l4g::auxiliary::number_literal_expression::FormatL4gNumberLiteralExpression
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gNumberLiteralExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gNumberLiteralExpression>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gNumberLiteralExpression {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gNumberLiteralExpression,
        crate::l4g::auxiliary::number_literal_expression::FormatL4gNumberLiteralExpression,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule :: new (self , crate :: l4g :: auxiliary :: number_literal_expression :: FormatL4gNumberLiteralExpression :: default ())
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gNumberLiteralExpression {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gNumberLiteralExpression,
        crate::l4g::auxiliary::number_literal_expression::FormatL4gNumberLiteralExpression,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule :: new (self , crate :: l4g :: auxiliary :: number_literal_expression :: FormatL4gNumberLiteralExpression :: default ())
    }
}
impl FormatRule<biome_l4g_syntax::L4gOmittedBound>
    for crate::l4g::auxiliary::omitted_bound::FormatL4gOmittedBound
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gOmittedBound,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gOmittedBound>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gOmittedBound {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gOmittedBound,
        crate::l4g::auxiliary::omitted_bound::FormatL4gOmittedBound,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::omitted_bound::FormatL4gOmittedBound::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gOmittedBound {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gOmittedBound,
        crate::l4g::auxiliary::omitted_bound::FormatL4gOmittedBound,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::omitted_bound::FormatL4gOmittedBound::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gOnErrorStatement>
    for crate::l4g::auxiliary::on_error_statement::FormatL4gOnErrorStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gOnErrorStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gOnErrorStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gOnErrorStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gOnErrorStatement,
        crate::l4g::auxiliary::on_error_statement::FormatL4gOnErrorStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::on_error_statement::FormatL4gOnErrorStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gOnErrorStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gOnErrorStatement,
        crate::l4g::auxiliary::on_error_statement::FormatL4gOnErrorStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::on_error_statement::FormatL4gOnErrorStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gOnEventCallStatement>
    for crate::l4g::auxiliary::on_event_call_statement::FormatL4gOnEventCallStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gOnEventCallStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gOnEventCallStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gOnEventCallStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gOnEventCallStatement,
        crate::l4g::auxiliary::on_event_call_statement::FormatL4gOnEventCallStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::on_event_call_statement::FormatL4gOnEventCallStatement::default(
            ),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gOnEventCallStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gOnEventCallStatement,
        crate::l4g::auxiliary::on_event_call_statement::FormatL4gOnEventCallStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::on_event_call_statement::FormatL4gOnEventCallStatement::default(
            ),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gOnEventGosubStatement>
    for crate::l4g::auxiliary::on_event_gosub_statement::FormatL4gOnEventGosubStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gOnEventGosubStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gOnEventGosubStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gOnEventGosubStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gOnEventGosubStatement,
        crate::l4g::auxiliary::on_event_gosub_statement::FormatL4gOnEventGosubStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule :: new (self , crate :: l4g :: auxiliary :: on_event_gosub_statement :: FormatL4gOnEventGosubStatement :: default ())
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gOnEventGosubStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gOnEventGosubStatement,
        crate::l4g::auxiliary::on_event_gosub_statement::FormatL4gOnEventGosubStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule :: new (self , crate :: l4g :: auxiliary :: on_event_gosub_statement :: FormatL4gOnEventGosubStatement :: default ())
    }
}
impl FormatRule<biome_l4g_syntax::L4gOrderByClause>
    for crate::l4g::auxiliary::order_by_clause::FormatL4gOrderByClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gOrderByClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gOrderByClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gOrderByClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gOrderByClause,
        crate::l4g::auxiliary::order_by_clause::FormatL4gOrderByClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::order_by_clause::FormatL4gOrderByClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gOrderByClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gOrderByClause,
        crate::l4g::auxiliary::order_by_clause::FormatL4gOrderByClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::order_by_clause::FormatL4gOrderByClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gOrderByKeyClause>
    for crate::l4g::auxiliary::order_by_key_clause::FormatL4gOrderByKeyClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gOrderByKeyClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gOrderByKeyClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gOrderByKeyClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gOrderByKeyClause,
        crate::l4g::auxiliary::order_by_key_clause::FormatL4gOrderByKeyClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::order_by_key_clause::FormatL4gOrderByKeyClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gOrderByKeyClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gOrderByKeyClause,
        crate::l4g::auxiliary::order_by_key_clause::FormatL4gOrderByKeyClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::order_by_key_clause::FormatL4gOrderByKeyClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gOrderByPartsClause>
    for crate::l4g::auxiliary::order_by_parts_clause::FormatL4gOrderByPartsClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gOrderByPartsClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gOrderByPartsClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gOrderByPartsClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gOrderByPartsClause,
        crate::l4g::auxiliary::order_by_parts_clause::FormatL4gOrderByPartsClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::order_by_parts_clause::FormatL4gOrderByPartsClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gOrderByPartsClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gOrderByPartsClause,
        crate::l4g::auxiliary::order_by_parts_clause::FormatL4gOrderByPartsClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::order_by_parts_clause::FormatL4gOrderByPartsClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gOrderKeyPart>
    for crate::l4g::auxiliary::order_key_part::FormatL4gOrderKeyPart
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gOrderKeyPart,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gOrderKeyPart>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gOrderKeyPart {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gOrderKeyPart,
        crate::l4g::auxiliary::order_key_part::FormatL4gOrderKeyPart,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::order_key_part::FormatL4gOrderKeyPart::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gOrderKeyPart {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gOrderKeyPart,
        crate::l4g::auxiliary::order_key_part::FormatL4gOrderKeyPart,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::order_key_part::FormatL4gOrderKeyPart::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gOrderWithClause>
    for crate::l4g::auxiliary::order_with_clause::FormatL4gOrderWithClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gOrderWithClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gOrderWithClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gOrderWithClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gOrderWithClause,
        crate::l4g::auxiliary::order_with_clause::FormatL4gOrderWithClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::order_with_clause::FormatL4gOrderWithClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gOrderWithClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gOrderWithClause,
        crate::l4g::auxiliary::order_with_clause::FormatL4gOrderWithClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::order_with_clause::FormatL4gOrderWithClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gParameters>
    for crate::l4g::auxiliary::parameters::FormatL4gParameters
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gParameters,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gParameters>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gParameters {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gParameters,
        crate::l4g::auxiliary::parameters::FormatL4gParameters,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::parameters::FormatL4gParameters::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gParameters {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gParameters,
        crate::l4g::auxiliary::parameters::FormatL4gParameters,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::parameters::FormatL4gParameters::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gParenthesizedExpression>
    for crate::l4g::auxiliary::parenthesized_expression::FormatL4gParenthesizedExpression
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gParenthesizedExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gParenthesizedExpression>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gParenthesizedExpression {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gParenthesizedExpression,
        crate::l4g::auxiliary::parenthesized_expression::FormatL4gParenthesizedExpression,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule :: new (self , crate :: l4g :: auxiliary :: parenthesized_expression :: FormatL4gParenthesizedExpression :: default ())
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gParenthesizedExpression {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gParenthesizedExpression,
        crate::l4g::auxiliary::parenthesized_expression::FormatL4gParenthesizedExpression,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule :: new (self , crate :: l4g :: auxiliary :: parenthesized_expression :: FormatL4gParenthesizedExpression :: default ())
    }
}
impl FormatRule<biome_l4g_syntax::L4gQualifiedName>
    for crate::l4g::auxiliary::qualified_name::FormatL4gQualifiedName
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gQualifiedName,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gQualifiedName>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gQualifiedName {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gQualifiedName,
        crate::l4g::auxiliary::qualified_name::FormatL4gQualifiedName,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::qualified_name::FormatL4gQualifiedName::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gQualifiedName {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gQualifiedName,
        crate::l4g::auxiliary::qualified_name::FormatL4gQualifiedName,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::qualified_name::FormatL4gQualifiedName::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gRangeExpression>
    for crate::l4g::auxiliary::range_expression::FormatL4gRangeExpression
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gRangeExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gRangeExpression>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gRangeExpression {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gRangeExpression,
        crate::l4g::auxiliary::range_expression::FormatL4gRangeExpression,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::range_expression::FormatL4gRangeExpression::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gRangeExpression {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gRangeExpression,
        crate::l4g::auxiliary::range_expression::FormatL4gRangeExpression,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::range_expression::FormatL4gRangeExpression::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gReadMode>
    for crate::l4g::auxiliary::read_mode::FormatL4gReadMode
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(&self, node: &biome_l4g_syntax::L4gReadMode, f: &mut L4gFormatter) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gReadMode>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gReadMode {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gReadMode,
        crate::l4g::auxiliary::read_mode::FormatL4gReadMode,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::read_mode::FormatL4gReadMode::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gReadMode {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gReadMode,
        crate::l4g::auxiliary::read_mode::FormatL4gReadMode,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::read_mode::FormatL4gReadMode::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gRepeatStatement>
    for crate::l4g::auxiliary::repeat_statement::FormatL4gRepeatStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gRepeatStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gRepeatStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gRepeatStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gRepeatStatement,
        crate::l4g::auxiliary::repeat_statement::FormatL4gRepeatStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::repeat_statement::FormatL4gRepeatStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gRepeatStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gRepeatStatement,
        crate::l4g::auxiliary::repeat_statement::FormatL4gRepeatStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::repeat_statement::FormatL4gRepeatStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gReturnStatement>
    for crate::l4g::auxiliary::return_statement::FormatL4gReturnStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gReturnStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gReturnStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gReturnStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gReturnStatement,
        crate::l4g::auxiliary::return_statement::FormatL4gReturnStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::return_statement::FormatL4gReturnStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gReturnStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gReturnStatement,
        crate::l4g::auxiliary::return_statement::FormatL4gReturnStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::return_statement::FormatL4gReturnStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gRoot> for crate::l4g::auxiliary::root::FormatL4gRoot {
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(&self, node: &biome_l4g_syntax::L4gRoot, f: &mut L4gFormatter) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gRoot>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gRoot {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gRoot,
        crate::l4g::auxiliary::root::FormatL4gRoot,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::l4g::auxiliary::root::FormatL4gRoot::default())
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gRoot {
    type Format =
        FormatOwnedWithRule<biome_l4g_syntax::L4gRoot, crate::l4g::auxiliary::root::FormatL4gRoot>;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::l4g::auxiliary::root::FormatL4gRoot::default())
    }
}
impl FormatRule<biome_l4g_syntax::L4gSizeClause>
    for crate::l4g::auxiliary::size_clause::FormatL4gSizeClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gSizeClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gSizeClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gSizeClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gSizeClause,
        crate::l4g::auxiliary::size_clause::FormatL4gSizeClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::size_clause::FormatL4gSizeClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gSizeClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gSizeClause,
        crate::l4g::auxiliary::size_clause::FormatL4gSizeClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::size_clause::FormatL4gSizeClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gSizedClause>
    for crate::l4g::auxiliary::sized_clause::FormatL4gSizedClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gSizedClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gSizedClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gSizedClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gSizedClause,
        crate::l4g::auxiliary::sized_clause::FormatL4gSizedClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::sized_clause::FormatL4gSizedClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gSizedClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gSizedClause,
        crate::l4g::auxiliary::sized_clause::FormatL4gSizedClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::sized_clause::FormatL4gSizedClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gSqlClause>
    for crate::l4g::auxiliary::sql_clause::FormatL4gSqlClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(&self, node: &biome_l4g_syntax::L4gSqlClause, f: &mut L4gFormatter) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gSqlClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gSqlClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gSqlClause,
        crate::l4g::auxiliary::sql_clause::FormatL4gSqlClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::sql_clause::FormatL4gSqlClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gSqlClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gSqlClause,
        crate::l4g::auxiliary::sql_clause::FormatL4gSqlClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::sql_clause::FormatL4gSqlClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gStatementSeparator>
    for crate::l4g::auxiliary::statement_separator::FormatL4gStatementSeparator
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gStatementSeparator,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gStatementSeparator>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gStatementSeparator {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gStatementSeparator,
        crate::l4g::auxiliary::statement_separator::FormatL4gStatementSeparator,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::statement_separator::FormatL4gStatementSeparator::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gStatementSeparator {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gStatementSeparator,
        crate::l4g::auxiliary::statement_separator::FormatL4gStatementSeparator,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::statement_separator::FormatL4gStatementSeparator::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gStepClause>
    for crate::l4g::auxiliary::step_clause::FormatL4gStepClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gStepClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gStepClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gStepClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gStepClause,
        crate::l4g::auxiliary::step_clause::FormatL4gStepClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::step_clause::FormatL4gStepClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gStepClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gStepClause,
        crate::l4g::auxiliary::step_clause::FormatL4gStepClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::step_clause::FormatL4gStepClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gStringLiteralExpression>
    for crate::l4g::auxiliary::string_literal_expression::FormatL4gStringLiteralExpression
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gStringLiteralExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gStringLiteralExpression>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gStringLiteralExpression {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gStringLiteralExpression,
        crate::l4g::auxiliary::string_literal_expression::FormatL4gStringLiteralExpression,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule :: new (self , crate :: l4g :: auxiliary :: string_literal_expression :: FormatL4gStringLiteralExpression :: default ())
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gStringLiteralExpression {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gStringLiteralExpression,
        crate::l4g::auxiliary::string_literal_expression::FormatL4gStringLiteralExpression,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule :: new (self , crate :: l4g :: auxiliary :: string_literal_expression :: FormatL4gStringLiteralExpression :: default ())
    }
}
impl FormatRule<biome_l4g_syntax::L4gSubprogStatement>
    for crate::l4g::auxiliary::subprog_statement::FormatL4gSubprogStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gSubprogStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gSubprogStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gSubprogStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gSubprogStatement,
        crate::l4g::auxiliary::subprog_statement::FormatL4gSubprogStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::subprog_statement::FormatL4gSubprogStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gSubprogStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gSubprogStatement,
        crate::l4g::auxiliary::subprog_statement::FormatL4gSubprogStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::subprog_statement::FormatL4gSubprogStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gTitledStatement>
    for crate::l4g::auxiliary::titled_statement::FormatL4gTitledStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gTitledStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gTitledStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gTitledStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gTitledStatement,
        crate::l4g::auxiliary::titled_statement::FormatL4gTitledStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::titled_statement::FormatL4gTitledStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gTitledStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gTitledStatement,
        crate::l4g::auxiliary::titled_statement::FormatL4gTitledStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::titled_statement::FormatL4gTitledStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gToClause>
    for crate::l4g::auxiliary::to_clause::FormatL4gToClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(&self, node: &biome_l4g_syntax::L4gToClause, f: &mut L4gFormatter) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gToClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gToClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gToClause,
        crate::l4g::auxiliary::to_clause::FormatL4gToClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::to_clause::FormatL4gToClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gToClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gToClause,
        crate::l4g::auxiliary::to_clause::FormatL4gToClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::to_clause::FormatL4gToClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gTransactionBlock>
    for crate::l4g::auxiliary::transaction_block::FormatL4gTransactionBlock
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gTransactionBlock,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gTransactionBlock>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gTransactionBlock {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gTransactionBlock,
        crate::l4g::auxiliary::transaction_block::FormatL4gTransactionBlock,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::transaction_block::FormatL4gTransactionBlock::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gTransactionBlock {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gTransactionBlock,
        crate::l4g::auxiliary::transaction_block::FormatL4gTransactionBlock,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::transaction_block::FormatL4gTransactionBlock::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gType> for crate::l4g::auxiliary::l4g_type::FormatL4gType {
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(&self, node: &biome_l4g_syntax::L4gType, f: &mut L4gFormatter) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gType>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gType {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gType,
        crate::l4g::auxiliary::l4g_type::FormatL4gType,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::l4g_type::FormatL4gType::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gType {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gType,
        crate::l4g::auxiliary::l4g_type::FormatL4gType,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::l4g_type::FormatL4gType::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gTypedDeclarationStatement>
    for crate::l4g::auxiliary::typed_declaration_statement::FormatL4gTypedDeclarationStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gTypedDeclarationStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gTypedDeclarationStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gTypedDeclarationStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gTypedDeclarationStatement,
        crate::l4g::auxiliary::typed_declaration_statement::FormatL4gTypedDeclarationStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule :: new (self , crate :: l4g :: auxiliary :: typed_declaration_statement :: FormatL4gTypedDeclarationStatement :: default ())
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gTypedDeclarationStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gTypedDeclarationStatement,
        crate::l4g::auxiliary::typed_declaration_statement::FormatL4gTypedDeclarationStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule :: new (self , crate :: l4g :: auxiliary :: typed_declaration_statement :: FormatL4gTypedDeclarationStatement :: default ())
    }
}
impl FormatRule<biome_l4g_syntax::L4gUnaryExpression>
    for crate::l4g::auxiliary::unary_expression::FormatL4gUnaryExpression
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gUnaryExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gUnaryExpression>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gUnaryExpression {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gUnaryExpression,
        crate::l4g::auxiliary::unary_expression::FormatL4gUnaryExpression,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::unary_expression::FormatL4gUnaryExpression::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gUnaryExpression {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gUnaryExpression,
        crate::l4g::auxiliary::unary_expression::FormatL4gUnaryExpression,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::unary_expression::FormatL4gUnaryExpression::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gUntilClause>
    for crate::l4g::auxiliary::until_clause::FormatL4gUntilClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gUntilClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gUntilClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gUntilClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gUntilClause,
        crate::l4g::auxiliary::until_clause::FormatL4gUntilClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::until_clause::FormatL4gUntilClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gUntilClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gUntilClause,
        crate::l4g::auxiliary::until_clause::FormatL4gUntilClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::until_clause::FormatL4gUntilClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gUsingClause>
    for crate::l4g::auxiliary::using_clause::FormatL4gUsingClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gUsingClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gUsingClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gUsingClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gUsingClause,
        crate::l4g::auxiliary::using_clause::FormatL4gUsingClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::using_clause::FormatL4gUsingClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gUsingClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gUsingClause,
        crate::l4g::auxiliary::using_clause::FormatL4gUsingClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::using_clause::FormatL4gUsingClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gWhenClause>
    for crate::l4g::auxiliary::when_clause::FormatL4gWhenClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gWhenClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gWhenClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gWhenClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gWhenClause,
        crate::l4g::auxiliary::when_clause::FormatL4gWhenClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::when_clause::FormatL4gWhenClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gWhenClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gWhenClause,
        crate::l4g::auxiliary::when_clause::FormatL4gWhenClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::when_clause::FormatL4gWhenClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gWhenDefaultClause>
    for crate::l4g::auxiliary::when_default_clause::FormatL4gWhenDefaultClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gWhenDefaultClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gWhenDefaultClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gWhenDefaultClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gWhenDefaultClause,
        crate::l4g::auxiliary::when_default_clause::FormatL4gWhenDefaultClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::when_default_clause::FormatL4gWhenDefaultClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gWhenDefaultClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gWhenDefaultClause,
        crate::l4g::auxiliary::when_default_clause::FormatL4gWhenDefaultClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::when_default_clause::FormatL4gWhenDefaultClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gWhereClause>
    for crate::l4g::auxiliary::where_clause::FormatL4gWhereClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gWhereClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gWhereClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gWhereClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gWhereClause,
        crate::l4g::auxiliary::where_clause::FormatL4gWhereClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::where_clause::FormatL4gWhereClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gWhereClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gWhereClause,
        crate::l4g::auxiliary::where_clause::FormatL4gWhereClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::where_clause::FormatL4gWhereClause::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gWhileStatement>
    for crate::l4g::auxiliary::while_statement::FormatL4gWhileStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gWhileStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gWhileStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gWhileStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gWhileStatement,
        crate::l4g::auxiliary::while_statement::FormatL4gWhileStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::while_statement::FormatL4gWhileStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gWhileStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gWhileStatement,
        crate::l4g::auxiliary::while_statement::FormatL4gWhileStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::while_statement::FormatL4gWhileStatement::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gWithAssignment>
    for crate::l4g::auxiliary::with_assignment::FormatL4gWithAssignment
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gWithAssignment,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gWithAssignment>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gWithAssignment {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gWithAssignment,
        crate::l4g::auxiliary::with_assignment::FormatL4gWithAssignment,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::with_assignment::FormatL4gWithAssignment::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gWithAssignment {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gWithAssignment,
        crate::l4g::auxiliary::with_assignment::FormatL4gWithAssignment,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::with_assignment::FormatL4gWithAssignment::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gWithClause>
    for crate::l4g::auxiliary::with_clause::FormatL4gWithClause
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gWithClause,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatNodeRule::<biome_l4g_syntax::L4gWithClause>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gWithClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gWithClause,
        crate::l4g::auxiliary::with_clause::FormatL4gWithClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::auxiliary::with_clause::FormatL4gWithClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gWithClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gWithClause,
        crate::l4g::auxiliary::with_clause::FormatL4gWithClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::auxiliary::with_clause::FormatL4gWithClause::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gCaseClauseList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gCaseClauseList,
        crate::l4g::lists::case_clause_list::FormatL4gCaseClauseList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::case_clause_list::FormatL4gCaseClauseList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gCaseClauseList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gCaseClauseList,
        crate::l4g::lists::case_clause_list::FormatL4gCaseClauseList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::case_clause_list::FormatL4gCaseClauseList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gClauseList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gClauseList,
        crate::l4g::lists::clause_list::FormatL4gClauseList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::clause_list::FormatL4gClauseList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gClauseList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gClauseList,
        crate::l4g::lists::clause_list::FormatL4gClauseList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::clause_list::FormatL4gClauseList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gCommandArgumentList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gCommandArgumentList,
        crate::l4g::lists::command_argument_list::FormatL4gCommandArgumentList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::command_argument_list::FormatL4gCommandArgumentList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gCommandArgumentList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gCommandArgumentList,
        crate::l4g::lists::command_argument_list::FormatL4gCommandArgumentList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::command_argument_list::FormatL4gCommandArgumentList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlClauseList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gControlClauseList,
        crate::l4g::lists::control_clause_list::FormatL4gControlClauseList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::control_clause_list::FormatL4gControlClauseList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlClauseList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gControlClauseList,
        crate::l4g::lists::control_clause_list::FormatL4gControlClauseList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::control_clause_list::FormatL4gControlClauseList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlColumnList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gControlColumnList,
        crate::l4g::lists::control_column_list::FormatL4gControlColumnList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::control_column_list::FormatL4gControlColumnList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gControlColumnList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gControlColumnList,
        crate::l4g::lists::control_column_list::FormatL4gControlColumnList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::control_column_list::FormatL4gControlColumnList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gDeclaratorList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gDeclaratorList,
        crate::l4g::lists::declarator_list::FormatL4gDeclaratorList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::declarator_list::FormatL4gDeclaratorList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gDeclaratorList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gDeclaratorList,
        crate::l4g::lists::declarator_list::FormatL4gDeclaratorList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::declarator_list::FormatL4gDeclaratorList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gDimensionBoundList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gDimensionBoundList,
        crate::l4g::lists::dimension_bound_list::FormatL4gDimensionBoundList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::dimension_bound_list::FormatL4gDimensionBoundList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gDimensionBoundList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gDimensionBoundList,
        crate::l4g::lists::dimension_bound_list::FormatL4gDimensionBoundList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::dimension_bound_list::FormatL4gDimensionBoundList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gDimensionList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gDimensionList,
        crate::l4g::lists::dimension_list::FormatL4gDimensionList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::dimension_list::FormatL4gDimensionList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gDimensionList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gDimensionList,
        crate::l4g::lists::dimension_list::FormatL4gDimensionList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::dimension_list::FormatL4gDimensionList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gElsifClauseList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gElsifClauseList,
        crate::l4g::lists::elsif_clause_list::FormatL4gElsifClauseList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::elsif_clause_list::FormatL4gElsifClauseList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gElsifClauseList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gElsifClauseList,
        crate::l4g::lists::elsif_clause_list::FormatL4gElsifClauseList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::elsif_clause_list::FormatL4gElsifClauseList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gExpressionList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gExpressionList,
        crate::l4g::lists::expression_list::FormatL4gExpressionList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::expression_list::FormatL4gExpressionList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gExpressionList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gExpressionList,
        crate::l4g::lists::expression_list::FormatL4gExpressionList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::expression_list::FormatL4gExpressionList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileColumnList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gFileColumnList,
        crate::l4g::lists::file_column_list::FormatL4gFileColumnList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::file_column_list::FormatL4gFileColumnList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileColumnList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gFileColumnList,
        crate::l4g::lists::file_column_list::FormatL4gFileColumnList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::file_column_list::FormatL4gFileColumnList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileDeclaratorList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gFileDeclaratorList,
        crate::l4g::lists::file_declarator_list::FormatL4gFileDeclaratorList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::file_declarator_list::FormatL4gFileDeclaratorList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gFileDeclaratorList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gFileDeclaratorList,
        crate::l4g::lists::file_declarator_list::FormatL4gFileDeclaratorList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::file_declarator_list::FormatL4gFileDeclaratorList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gForColumnList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gForColumnList,
        crate::l4g::lists::for_column_list::FormatL4gForColumnList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::for_column_list::FormatL4gForColumnList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gForColumnList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gForColumnList,
        crate::l4g::lists::for_column_list::FormatL4gForColumnList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::for_column_list::FormatL4gForColumnList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gKeyValueList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gKeyValueList,
        crate::l4g::lists::key_value_list::FormatL4gKeyValueList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::key_value_list::FormatL4gKeyValueList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gKeyValueList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gKeyValueList,
        crate::l4g::lists::key_value_list::FormatL4gKeyValueList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::key_value_list::FormatL4gKeyValueList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gMaskDeclaratorList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gMaskDeclaratorList,
        crate::l4g::lists::mask_declarator_list::FormatL4gMaskDeclaratorList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::mask_declarator_list::FormatL4gMaskDeclaratorList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gMaskDeclaratorList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gMaskDeclaratorList,
        crate::l4g::lists::mask_declarator_list::FormatL4gMaskDeclaratorList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::mask_declarator_list::FormatL4gMaskDeclaratorList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gNamePartList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gNamePartList,
        crate::l4g::lists::name_part_list::FormatL4gNamePartList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::name_part_list::FormatL4gNamePartList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gNamePartList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gNamePartList,
        crate::l4g::lists::name_part_list::FormatL4gNamePartList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::name_part_list::FormatL4gNamePartList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gOrderKeyPartList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gOrderKeyPartList,
        crate::l4g::lists::order_key_part_list::FormatL4gOrderKeyPartList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::order_key_part_list::FormatL4gOrderKeyPartList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gOrderKeyPartList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gOrderKeyPartList,
        crate::l4g::lists::order_key_part_list::FormatL4gOrderKeyPartList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::order_key_part_list::FormatL4gOrderKeyPartList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gParameterList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gParameterList,
        crate::l4g::lists::parameter_list::FormatL4gParameterList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::parameter_list::FormatL4gParameterList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gParameterList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gParameterList,
        crate::l4g::lists::parameter_list::FormatL4gParameterList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::parameter_list::FormatL4gParameterList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gStatementList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gStatementList,
        crate::l4g::lists::statement_list::FormatL4gStatementList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::statement_list::FormatL4gStatementList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gStatementList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gStatementList,
        crate::l4g::lists::statement_list::FormatL4gStatementList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::statement_list::FormatL4gStatementList::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gWithOperandList {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gWithOperandList,
        crate::l4g::lists::with_operand_list::FormatL4gWithOperandList,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::lists::with_operand_list::FormatL4gWithOperandList::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gWithOperandList {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gWithOperandList,
        crate::l4g::lists::with_operand_list::FormatL4gWithOperandList,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::lists::with_operand_list::FormatL4gWithOperandList::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gBogus> for crate::l4g::bogus::bogus::FormatL4gBogus {
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(&self, node: &biome_l4g_syntax::L4gBogus, f: &mut L4gFormatter) -> FormatResult<()> {
        FormatBogusNodeRule::<biome_l4g_syntax::L4gBogus>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogus {
    type Format<'a> =
        FormatRefWithRule<'a, biome_l4g_syntax::L4gBogus, crate::l4g::bogus::bogus::FormatL4gBogus>;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::l4g::bogus::bogus::FormatL4gBogus::default())
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogus {
    type Format =
        FormatOwnedWithRule<biome_l4g_syntax::L4gBogus, crate::l4g::bogus::bogus::FormatL4gBogus>;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::l4g::bogus::bogus::FormatL4gBogus::default())
    }
}
impl FormatRule<biome_l4g_syntax::L4gBogusDeclarator>
    for crate::l4g::bogus::bogus_declarator::FormatL4gBogusDeclarator
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gBogusDeclarator,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatBogusNodeRule::<biome_l4g_syntax::L4gBogusDeclarator>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusDeclarator {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gBogusDeclarator,
        crate::l4g::bogus::bogus_declarator::FormatL4gBogusDeclarator,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::bogus::bogus_declarator::FormatL4gBogusDeclarator::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusDeclarator {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gBogusDeclarator,
        crate::l4g::bogus::bogus_declarator::FormatL4gBogusDeclarator,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::bogus::bogus_declarator::FormatL4gBogusDeclarator::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gBogusExpression>
    for crate::l4g::bogus::bogus_expression::FormatL4gBogusExpression
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gBogusExpression,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatBogusNodeRule::<biome_l4g_syntax::L4gBogusExpression>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusExpression {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gBogusExpression,
        crate::l4g::bogus::bogus_expression::FormatL4gBogusExpression,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::bogus::bogus_expression::FormatL4gBogusExpression::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusExpression {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gBogusExpression,
        crate::l4g::bogus::bogus_expression::FormatL4gBogusExpression,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::bogus::bogus_expression::FormatL4gBogusExpression::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gBogusFileColumn>
    for crate::l4g::bogus::bogus_file_column::FormatL4gBogusFileColumn
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gBogusFileColumn,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatBogusNodeRule::<biome_l4g_syntax::L4gBogusFileColumn>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusFileColumn {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gBogusFileColumn,
        crate::l4g::bogus::bogus_file_column::FormatL4gBogusFileColumn,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::bogus::bogus_file_column::FormatL4gBogusFileColumn::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusFileColumn {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gBogusFileColumn,
        crate::l4g::bogus::bogus_file_column::FormatL4gBogusFileColumn,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::bogus::bogus_file_column::FormatL4gBogusFileColumn::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gBogusFileDeclarator>
    for crate::l4g::bogus::bogus_file_declarator::FormatL4gBogusFileDeclarator
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gBogusFileDeclarator,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatBogusNodeRule::<biome_l4g_syntax::L4gBogusFileDeclarator>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusFileDeclarator {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gBogusFileDeclarator,
        crate::l4g::bogus::bogus_file_declarator::FormatL4gBogusFileDeclarator,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::bogus::bogus_file_declarator::FormatL4gBogusFileDeclarator::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusFileDeclarator {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gBogusFileDeclarator,
        crate::l4g::bogus::bogus_file_declarator::FormatL4gBogusFileDeclarator,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::bogus::bogus_file_declarator::FormatL4gBogusFileDeclarator::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gBogusForColumn>
    for crate::l4g::bogus::bogus_for_column::FormatL4gBogusForColumn
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gBogusForColumn,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatBogusNodeRule::<biome_l4g_syntax::L4gBogusForColumn>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusForColumn {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gBogusForColumn,
        crate::l4g::bogus::bogus_for_column::FormatL4gBogusForColumn,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::bogus::bogus_for_column::FormatL4gBogusForColumn::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusForColumn {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gBogusForColumn,
        crate::l4g::bogus::bogus_for_column::FormatL4gBogusForColumn,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::bogus::bogus_for_column::FormatL4gBogusForColumn::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gBogusMaskDeclarator>
    for crate::l4g::bogus::bogus_mask_declarator::FormatL4gBogusMaskDeclarator
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gBogusMaskDeclarator,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatBogusNodeRule::<biome_l4g_syntax::L4gBogusMaskDeclarator>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusMaskDeclarator {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gBogusMaskDeclarator,
        crate::l4g::bogus::bogus_mask_declarator::FormatL4gBogusMaskDeclarator,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::bogus::bogus_mask_declarator::FormatL4gBogusMaskDeclarator::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusMaskDeclarator {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gBogusMaskDeclarator,
        crate::l4g::bogus::bogus_mask_declarator::FormatL4gBogusMaskDeclarator,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::bogus::bogus_mask_declarator::FormatL4gBogusMaskDeclarator::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gBogusNamePart>
    for crate::l4g::bogus::bogus_name_part::FormatL4gBogusNamePart
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gBogusNamePart,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatBogusNodeRule::<biome_l4g_syntax::L4gBogusNamePart>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusNamePart {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gBogusNamePart,
        crate::l4g::bogus::bogus_name_part::FormatL4gBogusNamePart,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::bogus::bogus_name_part::FormatL4gBogusNamePart::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusNamePart {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gBogusNamePart,
        crate::l4g::bogus::bogus_name_part::FormatL4gBogusNamePart,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::bogus::bogus_name_part::FormatL4gBogusNamePart::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gBogusParameter>
    for crate::l4g::bogus::bogus_parameter::FormatL4gBogusParameter
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gBogusParameter,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatBogusNodeRule::<biome_l4g_syntax::L4gBogusParameter>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusParameter {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gBogusParameter,
        crate::l4g::bogus::bogus_parameter::FormatL4gBogusParameter,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::bogus::bogus_parameter::FormatL4gBogusParameter::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusParameter {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gBogusParameter,
        crate::l4g::bogus::bogus_parameter::FormatL4gBogusParameter,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::bogus::bogus_parameter::FormatL4gBogusParameter::default(),
        )
    }
}
impl FormatRule<biome_l4g_syntax::L4gBogusStatement>
    for crate::l4g::bogus::bogus_statement::FormatL4gBogusStatement
{
    type Context = L4gFormatContext;
    #[inline(always)]
    fn fmt(
        &self,
        node: &biome_l4g_syntax::L4gBogusStatement,
        f: &mut L4gFormatter,
    ) -> FormatResult<()> {
        FormatBogusNodeRule::<biome_l4g_syntax::L4gBogusStatement>::fmt(self, node, f)
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::L4gBogusStatement,
        crate::l4g::bogus::bogus_statement::FormatL4gBogusStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::bogus::bogus_statement::FormatL4gBogusStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::L4gBogusStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::L4gBogusStatement,
        crate::l4g::bogus::bogus_statement::FormatL4gBogusStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::bogus::bogus_statement::FormatL4gBogusStatement::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gCallTarget {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gCallTarget,
        crate::l4g::any::call_target::FormatAnyL4gCallTarget,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::call_target::FormatAnyL4gCallTarget::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gCallTarget {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gCallTarget,
        crate::l4g::any::call_target::FormatAnyL4gCallTarget,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::call_target::FormatAnyL4gCallTarget::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gCaseClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gCaseClause,
        crate::l4g::any::case_clause::FormatAnyL4gCaseClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::case_clause::FormatAnyL4gCaseClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gCaseClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gCaseClause,
        crate::l4g::any::case_clause::FormatAnyL4gCaseClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::case_clause::FormatAnyL4gCaseClause::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gClause,
        crate::l4g::any::clause::FormatAnyL4gClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::l4g::any::clause::FormatAnyL4gClause::default())
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gClause,
        crate::l4g::any::clause::FormatAnyL4gClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::l4g::any::clause::FormatAnyL4gClause::default())
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gCommandArgument {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gCommandArgument,
        crate::l4g::any::command_argument::FormatAnyL4gCommandArgument,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::command_argument::FormatAnyL4gCommandArgument::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gCommandArgument {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gCommandArgument,
        crate::l4g::any::command_argument::FormatAnyL4gCommandArgument,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::command_argument::FormatAnyL4gCommandArgument::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gControlClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gControlClause,
        crate::l4g::any::control_clause::FormatAnyL4gControlClause,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::control_clause::FormatAnyL4gControlClause::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gControlClause {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gControlClause,
        crate::l4g::any::control_clause::FormatAnyL4gControlClause,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::control_clause::FormatAnyL4gControlClause::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gDeclarator {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gDeclarator,
        crate::l4g::any::declarator::FormatAnyL4gDeclarator,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::declarator::FormatAnyL4gDeclarator::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gDeclarator {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gDeclarator,
        crate::l4g::any::declarator::FormatAnyL4gDeclarator,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::declarator::FormatAnyL4gDeclarator::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gDeclaratorUsing {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gDeclaratorUsing,
        crate::l4g::any::declarator_using::FormatAnyL4gDeclaratorUsing,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::declarator_using::FormatAnyL4gDeclaratorUsing::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gDeclaratorUsing {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gDeclaratorUsing,
        crate::l4g::any::declarator_using::FormatAnyL4gDeclaratorUsing,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::declarator_using::FormatAnyL4gDeclaratorUsing::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gDimensionBound {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gDimensionBound,
        crate::l4g::any::dimension_bound::FormatAnyL4gDimensionBound,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::dimension_bound::FormatAnyL4gDimensionBound::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gDimensionBound {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gDimensionBound,
        crate::l4g::any::dimension_bound::FormatAnyL4gDimensionBound,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::dimension_bound::FormatAnyL4gDimensionBound::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gExpression {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gExpression,
        crate::l4g::any::expression::FormatAnyL4gExpression,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::expression::FormatAnyL4gExpression::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gExpression {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gExpression,
        crate::l4g::any::expression::FormatAnyL4gExpression,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::expression::FormatAnyL4gExpression::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gFileColumn {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gFileColumn,
        crate::l4g::any::file_column::FormatAnyL4gFileColumn,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::file_column::FormatAnyL4gFileColumn::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gFileColumn {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gFileColumn,
        crate::l4g::any::file_column::FormatAnyL4gFileColumn,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::file_column::FormatAnyL4gFileColumn::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gFileDeclarator {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gFileDeclarator,
        crate::l4g::any::file_declarator::FormatAnyL4gFileDeclarator,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::file_declarator::FormatAnyL4gFileDeclarator::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gFileDeclarator {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gFileDeclarator,
        crate::l4g::any::file_declarator::FormatAnyL4gFileDeclarator,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::file_declarator::FormatAnyL4gFileDeclarator::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gFileName {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gFileName,
        crate::l4g::any::file_name::FormatAnyL4gFileName,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::file_name::FormatAnyL4gFileName::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gFileName {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gFileName,
        crate::l4g::any::file_name::FormatAnyL4gFileName,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::file_name::FormatAnyL4gFileName::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gFileSource {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gFileSource,
        crate::l4g::any::file_source::FormatAnyL4gFileSource,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::file_source::FormatAnyL4gFileSource::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gFileSource {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gFileSource,
        crate::l4g::any::file_source::FormatAnyL4gFileSource,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::file_source::FormatAnyL4gFileSource::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gForColumn {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gForColumn,
        crate::l4g::any::for_column::FormatAnyL4gForColumn,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::for_column::FormatAnyL4gForColumn::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gForColumn {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gForColumn,
        crate::l4g::any::for_column::FormatAnyL4gForColumn,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::for_column::FormatAnyL4gForColumn::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gForHeader {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gForHeader,
        crate::l4g::any::for_header::FormatAnyL4gForHeader,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::for_header::FormatAnyL4gForHeader::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gForHeader {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gForHeader,
        crate::l4g::any::for_header::FormatAnyL4gForHeader,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::for_header::FormatAnyL4gForHeader::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gMaskDeclarator {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gMaskDeclarator,
        crate::l4g::any::mask_declarator::FormatAnyL4gMaskDeclarator,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::mask_declarator::FormatAnyL4gMaskDeclarator::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gMaskDeclarator {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gMaskDeclarator,
        crate::l4g::any::mask_declarator::FormatAnyL4gMaskDeclarator,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::mask_declarator::FormatAnyL4gMaskDeclarator::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gNamePart {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gNamePart,
        crate::l4g::any::name_part::FormatAnyL4gNamePart,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::name_part::FormatAnyL4gNamePart::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gNamePart {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gNamePart,
        crate::l4g::any::name_part::FormatAnyL4gNamePart,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::name_part::FormatAnyL4gNamePart::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gParameter {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gParameter,
        crate::l4g::any::parameter::FormatAnyL4gParameter,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::parameter::FormatAnyL4gParameter::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gParameter {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gParameter,
        crate::l4g::any::parameter::FormatAnyL4gParameter,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::parameter::FormatAnyL4gParameter::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gStatement {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gStatement,
        crate::l4g::any::statement::FormatAnyL4gStatement,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::statement::FormatAnyL4gStatement::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gStatement {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gStatement,
        crate::l4g::any::statement::FormatAnyL4gStatement,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::statement::FormatAnyL4gStatement::default(),
        )
    }
}
impl AsFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gWithOperand {
    type Format<'a> = FormatRefWithRule<
        'a,
        biome_l4g_syntax::AnyL4gWithOperand,
        crate::l4g::any::with_operand::FormatAnyL4gWithOperand,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::l4g::any::with_operand::FormatAnyL4gWithOperand::default(),
        )
    }
}
impl IntoFormat<L4gFormatContext> for biome_l4g_syntax::AnyL4gWithOperand {
    type Format = FormatOwnedWithRule<
        biome_l4g_syntax::AnyL4gWithOperand,
        crate::l4g::any::with_operand::FormatAnyL4gWithOperand,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::l4g::any::with_operand::FormatAnyL4gWithOperand::default(),
        )
    }
}
