//! Generated file, do not edit by hand, see `xtask/codegen`

use crate::{
    L4gLanguage as Language, L4gSyntaxElement as SyntaxElement,
    L4gSyntaxElementChildren as SyntaxElementChildren,
    L4gSyntaxKind::{self as SyntaxKind, *},
    L4gSyntaxList as SyntaxList, L4gSyntaxNode as SyntaxNode, L4gSyntaxToken as SyntaxToken,
    macros::map_syntax_node,
};
use biome_rowan::{
    AstNode, AstNodeList, AstNodeListIterator, AstSeparatedList, AstSeparatedListNodesIterator,
    RawSyntaxKind, SyntaxKindSet, SyntaxResult, support,
};
use serde::ser::SerializeSeq;
use serde::{Serialize, Serializer};
use std::fmt::{Debug, Formatter};
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gAliasBinding {
    pub(crate) syntax: SyntaxNode,
}
impl L4gAliasBinding {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gAliasBindingFields {
        L4gAliasBindingFields {
            l_brack_token: self.l_brack_token(),
            prefix: self.prefix(),
            name: self.name(),
            r_brack_token: self.r_brack_token(),
        }
    }
    pub fn l_brack_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn prefix(&self) -> Option<L4gClassPrefix> {
        support::node(&self.syntax, 1usize)
    }
    pub fn name(&self) -> Option<L4gNameBinding> {
        support::node(&self.syntax, 2usize)
    }
    pub fn r_brack_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 3usize)
    }
}
impl Serialize for L4gAliasBinding {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gAliasBindingFields {
    pub l_brack_token: SyntaxResult<SyntaxToken>,
    pub prefix: Option<L4gClassPrefix>,
    pub name: Option<L4gNameBinding>,
    pub r_brack_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gAliasReference {
    pub(crate) syntax: SyntaxNode,
}
impl L4gAliasReference {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gAliasReferenceFields {
        L4gAliasReferenceFields {
            value_token: self.value_token(),
        }
    }
    pub fn value_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
}
impl Serialize for L4gAliasReference {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gAliasReferenceFields {
    pub value_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gAllocGroupClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gAllocGroupClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gAllocGroupClauseFields {
        L4gAllocGroupClauseFields {
            keyword_token: self.keyword_token(),
            group: self.group(),
        }
    }
    pub fn keyword_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn group(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gAllocGroupClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gAllocGroupClauseFields {
    pub keyword_token: SyntaxResult<SyntaxToken>,
    pub group: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gArguments {
    pub(crate) syntax: SyntaxNode,
}
impl L4gArguments {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gArgumentsFields {
        L4gArgumentsFields {
            l_paren_token: self.l_paren_token(),
            arguments: self.arguments(),
            r_paren_token: self.r_paren_token(),
        }
    }
    pub fn l_paren_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn arguments(&self) -> L4gExpressionList {
        support::list(&self.syntax, 1usize)
    }
    pub fn r_paren_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 2usize)
    }
}
impl Serialize for L4gArguments {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gArgumentsFields {
    pub l_paren_token: SyntaxResult<SyntaxToken>,
    pub arguments: L4gExpressionList,
    pub r_paren_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gAsAliasClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gAsAliasClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gAsAliasClauseFields {
        L4gAsAliasClauseFields {
            as_token: self.as_token(),
            alias: self.alias(),
        }
    }
    pub fn as_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn alias(&self) -> SyntaxResult<L4gAliasBinding> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gAsAliasClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gAsAliasClauseFields {
    pub as_token: SyntaxResult<SyntaxToken>,
    pub alias: SyntaxResult<L4gAliasBinding>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gAsClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gAsClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gAsClauseFields {
        L4gAsClauseFields {
            as_token: self.as_token(),
            targets: self.targets(),
        }
    }
    pub fn as_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn targets(&self) -> L4gExpressionList {
        support::list(&self.syntax, 1usize)
    }
}
impl Serialize for L4gAsClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gAsClauseFields {
    pub as_token: SyntaxResult<SyntaxToken>,
    pub targets: L4gExpressionList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gAssignmentStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gAssignmentStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gAssignmentStatementFields {
        L4gAssignmentStatementFields {
            target: self.target(),
            operator: self.operator(),
            value: self.value(),
        }
    }
    pub fn target(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn operator(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn value(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gAssignmentStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gAssignmentStatementFields {
    pub target: SyntaxResult<AnyL4gExpression>,
    pub operator: SyntaxResult<SyntaxToken>,
    pub value: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gBinaryExpression {
    pub(crate) syntax: SyntaxNode,
}
impl L4gBinaryExpression {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gBinaryExpressionFields {
        L4gBinaryExpressionFields {
            left: self.left(),
            operator: self.operator(),
            right: self.right(),
        }
    }
    pub fn left(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn operator(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn right(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gBinaryExpression {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gBinaryExpressionFields {
    pub left: SyntaxResult<AnyL4gExpression>,
    pub operator: SyntaxResult<SyntaxToken>,
    pub right: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gCallExpression {
    pub(crate) syntax: SyntaxNode,
}
impl L4gCallExpression {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gCallExpressionFields {
        L4gCallExpressionFields {
            callee: self.callee(),
            arguments: self.arguments(),
        }
    }
    pub fn callee(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn arguments(&self) -> SyntaxResult<L4gArguments> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gCallExpression {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gCallExpressionFields {
    pub callee: SyntaxResult<AnyL4gExpression>,
    pub arguments: SyntaxResult<L4gArguments>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gCallStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gCallStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gCallStatementFields {
        L4gCallStatementFields {
            call_token: self.call_token(),
            name: self.name(),
            arguments: self.arguments(),
            with: self.with(),
            from: self.from(),
        }
    }
    pub fn call_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn name(&self) -> SyntaxResult<AnyL4gCallTarget> {
        support::required_node(&self.syntax, 1usize)
    }
    pub fn arguments(&self) -> Option<L4gArguments> {
        support::node(&self.syntax, 2usize)
    }
    pub fn with(&self) -> Option<L4gCallWithClause> {
        support::node(&self.syntax, 3usize)
    }
    pub fn from(&self) -> Option<L4gFromClause> {
        support::node(&self.syntax, 4usize)
    }
}
impl Serialize for L4gCallStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gCallStatementFields {
    pub call_token: SyntaxResult<SyntaxToken>,
    pub name: SyntaxResult<AnyL4gCallTarget>,
    pub arguments: Option<L4gArguments>,
    pub with: Option<L4gCallWithClause>,
    pub from: Option<L4gFromClause>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gCallWithClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gCallWithClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gCallWithClauseFields {
        L4gCallWithClauseFields {
            with_token: self.with_token(),
            arguments: self.arguments(),
        }
    }
    pub fn with_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn arguments(&self) -> L4gExpressionList {
        support::list(&self.syntax, 1usize)
    }
}
impl Serialize for L4gCallWithClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gCallWithClauseFields {
    pub with_token: SyntaxResult<SyntaxToken>,
    pub arguments: L4gExpressionList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gCaseStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gCaseStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gCaseStatementFields {
        L4gCaseStatementFields {
            case_token: self.case_token(),
            subject: self.subject(),
            body: self.body(),
            clauses: self.clauses(),
            endcase_token: self.endcase_token(),
        }
    }
    pub fn case_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn subject(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
    pub fn body(&self) -> L4gStatementList {
        support::list(&self.syntax, 2usize)
    }
    pub fn clauses(&self) -> L4gCaseClauseList {
        support::list(&self.syntax, 3usize)
    }
    pub fn endcase_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 4usize)
    }
}
impl Serialize for L4gCaseStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gCaseStatementFields {
    pub case_token: SyntaxResult<SyntaxToken>,
    pub subject: SyntaxResult<AnyL4gExpression>,
    pub body: L4gStatementList,
    pub clauses: L4gCaseClauseList,
    pub endcase_token: Option<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gClassPrefix {
    pub(crate) syntax: SyntaxNode,
}
impl L4gClassPrefix {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gClassPrefixFields {
        L4gClassPrefixFields {
            value_token: self.value_token(),
            colon_token: self.colon_token(),
        }
    }
    pub fn value_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn colon_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
}
impl Serialize for L4gClassPrefix {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gClassPrefixFields {
    pub value_token: SyntaxResult<SyntaxToken>,
    pub colon_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gClassReference {
    pub(crate) syntax: SyntaxNode,
}
impl L4gClassReference {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gClassReferenceFields {
        L4gClassReferenceFields {
            l_brack_token: self.l_brack_token(),
            prefix: self.prefix(),
            alias: self.alias(),
            r_brack_token: self.r_brack_token(),
        }
    }
    pub fn l_brack_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn prefix(&self) -> Option<L4gClassPrefix> {
        support::node(&self.syntax, 1usize)
    }
    pub fn alias(&self) -> Option<L4gAliasReference> {
        support::node(&self.syntax, 2usize)
    }
    pub fn r_brack_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 3usize)
    }
}
impl Serialize for L4gClassReference {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gClassReferenceFields {
    pub l_brack_token: SyntaxResult<SyntaxToken>,
    pub prefix: Option<L4gClassPrefix>,
    pub alias: Option<L4gAliasReference>,
    pub r_brack_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gCommandClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gCommandClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gCommandClauseFields {
        L4gCommandClauseFields {
            keyword: self.keyword(),
            operands: self.operands(),
        }
    }
    pub fn keyword(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn operands(&self) -> L4gExpressionList {
        support::list(&self.syntax, 1usize)
    }
}
impl Serialize for L4gCommandClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gCommandClauseFields {
    pub keyword: SyntaxResult<SyntaxToken>,
    pub operands: L4gExpressionList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gCommandPunctuation {
    pub(crate) syntax: SyntaxNode,
}
impl L4gCommandPunctuation {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gCommandPunctuationFields {
        L4gCommandPunctuationFields {
            value_token: self.value_token(),
        }
    }
    pub fn value_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
}
impl Serialize for L4gCommandPunctuation {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gCommandPunctuationFields {
    pub value_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gCommandStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gCommandStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gCommandStatementFields {
        L4gCommandStatementFields {
            verb: self.verb(),
            arguments: self.arguments(),
        }
    }
    pub fn verb(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn arguments(&self) -> L4gCommandArgumentList {
        support::list(&self.syntax, 1usize)
    }
}
impl Serialize for L4gCommandStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gCommandStatementFields {
    pub verb: SyntaxResult<SyntaxToken>,
    pub arguments: L4gCommandArgumentList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gControlBoxClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gControlBoxClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gControlBoxClauseFields {
        L4gControlBoxClauseFields {
            word: self.word(),
            alias: self.alias(),
            source: self.source(),
            columns: self.columns(),
        }
    }
    pub fn word(&self) -> SyntaxResult<L4gLiteralName> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn alias(&self) -> SyntaxResult<L4gAliasBinding> {
        support::required_node(&self.syntax, 1usize)
    }
    pub fn source(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 2usize)
    }
    pub fn columns(&self) -> L4gControlColumnList {
        support::list(&self.syntax, 3usize)
    }
}
impl Serialize for L4gControlBoxClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gControlBoxClauseFields {
    pub word: SyntaxResult<L4gLiteralName>,
    pub alias: SyntaxResult<L4gAliasBinding>,
    pub source: SyntaxResult<AnyL4gExpression>,
    pub columns: L4gControlColumnList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gControlColumn {
    pub(crate) syntax: SyntaxNode,
}
impl L4gControlColumn {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gControlColumnFields {
        L4gControlColumnFields {
            value: self.value(),
            using: self.using(),
            titled: self.titled(),
            separator_token: self.separator_token(),
        }
    }
    pub fn value(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn using(&self) -> Option<L4gControlColumnUsing> {
        support::node(&self.syntax, 1usize)
    }
    pub fn titled(&self) -> Option<L4gControlWordClause> {
        support::node(&self.syntax, 2usize)
    }
    pub fn separator_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 3usize)
    }
}
impl Serialize for L4gControlColumn {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gControlColumnFields {
    pub value: SyntaxResult<AnyL4gExpression>,
    pub using: Option<L4gControlColumnUsing>,
    pub titled: Option<L4gControlWordClause>,
    pub separator_token: Option<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gControlColumnUsing {
    pub(crate) syntax: SyntaxNode,
}
impl L4gControlColumnUsing {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gControlColumnUsingFields {
        L4gControlColumnUsingFields {
            using_token: self.using_token(),
            pattern: self.pattern(),
        }
    }
    pub fn using_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn pattern(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gControlColumnUsing {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gControlColumnUsingFields {
    pub using_token: SyntaxResult<SyntaxToken>,
    pub pattern: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gControlDeclarationStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gControlDeclarationStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gControlDeclarationStatementFields {
        L4gControlDeclarationStatementFields {
            default_token: self.default_token(),
            scope: self.scope(),
            control: self.control(),
            title: self.title(),
            clauses: self.clauses(),
        }
    }
    pub fn default_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 0usize)
    }
    pub fn scope(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn control(&self) -> SyntaxResult<L4gLiteralName> {
        support::required_node(&self.syntax, 2usize)
    }
    pub fn title(&self) -> Option<AnyL4gExpression> {
        support::node(&self.syntax, 3usize)
    }
    pub fn clauses(&self) -> L4gControlClauseList {
        support::list(&self.syntax, 4usize)
    }
}
impl Serialize for L4gControlDeclarationStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gControlDeclarationStatementFields {
    pub default_token: Option<SyntaxToken>,
    pub scope: SyntaxResult<SyntaxToken>,
    pub control: SyntaxResult<L4gLiteralName>,
    pub title: Option<AnyL4gExpression>,
    pub clauses: L4gControlClauseList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gControlFolderClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gControlFolderClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gControlFolderClauseFields {
        L4gControlFolderClauseFields {
            separator_token: self.separator_token(),
            word: self.word(),
            mask: self.mask(),
        }
    }
    pub fn separator_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 0usize)
    }
    pub fn word(&self) -> SyntaxResult<L4gLiteralName> {
        support::required_node(&self.syntax, 1usize)
    }
    pub fn mask(&self) -> SyntaxResult<L4gControlMaskClause> {
        support::required_node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gControlFolderClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gControlFolderClauseFields {
    pub separator_token: Option<SyntaxToken>,
    pub word: SyntaxResult<L4gLiteralName>,
    pub mask: SyntaxResult<L4gControlMaskClause>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gControlMaskClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gControlMaskClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gControlMaskClauseFields {
        L4gControlMaskClauseFields {
            mask_token: self.mask_token(),
            mask: self.mask(),
        }
    }
    pub fn mask_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn mask(&self) -> SyntaxResult<L4gAliasBinding> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gControlMaskClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gControlMaskClauseFields {
    pub mask_token: SyntaxResult<SyntaxToken>,
    pub mask: SyntaxResult<L4gAliasBinding>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gControlWithClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gControlWithClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gControlWithClauseFields {
        L4gControlWithClauseFields {
            with_token: self.with_token(),
            value: self.value(),
        }
    }
    pub fn with_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn value(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gControlWithClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gControlWithClauseFields {
    pub with_token: SyntaxResult<SyntaxToken>,
    pub value: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gControlWordClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gControlWordClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gControlWordClauseFields {
        L4gControlWordClauseFields {
            word: self.word(),
            value: self.value(),
        }
    }
    pub fn word(&self) -> SyntaxResult<L4gLiteralName> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn value(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gControlWordClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gControlWordClauseFields {
    pub word: SyntaxResult<L4gLiteralName>,
    pub value: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gDatabaseKey {
    pub(crate) syntax: SyntaxNode,
}
impl L4gDatabaseKey {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gDatabaseKeyFields {
        L4gDatabaseKeyFields {
            name_token: self.name_token(),
            eq_token: self.eq_token(),
            value: self.value(),
        }
    }
    pub fn name_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 0usize)
    }
    pub fn eq_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn value(&self) -> Option<AnyL4gExpression> {
        support::node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gDatabaseKey {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gDatabaseKeyFields {
    pub name_token: Option<SyntaxToken>,
    pub eq_token: SyntaxResult<SyntaxToken>,
    pub value: Option<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gDatabaseStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gDatabaseStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gDatabaseStatementFields {
        L4gDatabaseStatementFields {
            verb: self.verb(),
            targets: self.targets(),
            mode: self.mode(),
            clauses: self.clauses(),
        }
    }
    pub fn verb(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn targets(&self) -> L4gExpressionList {
        support::list(&self.syntax, 1usize)
    }
    pub fn mode(&self) -> Option<L4gReadMode> {
        support::node(&self.syntax, 2usize)
    }
    pub fn clauses(&self) -> L4gClauseList {
        support::list(&self.syntax, 3usize)
    }
}
impl Serialize for L4gDatabaseStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gDatabaseStatementFields {
    pub verb: SyntaxResult<SyntaxToken>,
    pub targets: L4gExpressionList,
    pub mode: Option<L4gReadMode>,
    pub clauses: L4gClauseList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gDateLiteralExpression {
    pub(crate) syntax: SyntaxNode,
}
impl L4gDateLiteralExpression {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gDateLiteralExpressionFields {
        L4gDateLiteralExpressionFields {
            value_token: self.value_token(),
        }
    }
    pub fn value_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
}
impl Serialize for L4gDateLiteralExpression {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gDateLiteralExpressionFields {
    pub value_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gDeclarationStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gDeclarationStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gDeclarationStatementFields {
        L4gDeclarationStatementFields {
            default_token: self.default_token(),
            scope: self.scope(),
            ty: self.ty(),
            declarators: self.declarators(),
        }
    }
    pub fn default_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 0usize)
    }
    pub fn scope(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn ty(&self) -> Option<L4gType> {
        support::node(&self.syntax, 2usize)
    }
    pub fn declarators(&self) -> L4gDeclaratorList {
        support::list(&self.syntax, 3usize)
    }
}
impl Serialize for L4gDeclarationStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gDeclarationStatementFields {
    pub default_token: Option<SyntaxToken>,
    pub scope: SyntaxResult<SyntaxToken>,
    pub ty: Option<L4gType>,
    pub declarators: L4gDeclaratorList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gDeclarator {
    pub(crate) syntax: SyntaxNode,
}
impl L4gDeclarator {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gDeclaratorFields {
        L4gDeclaratorFields {
            name: self.name(),
            size: self.size(),
            dimensions: self.dimensions(),
            sized: self.sized(),
            using: self.using(),
        }
    }
    pub fn name(&self) -> SyntaxResult<L4gNameBinding> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn size(&self) -> Option<L4gSizeClause> {
        support::node(&self.syntax, 1usize)
    }
    pub fn dimensions(&self) -> L4gDimensionList {
        support::list(&self.syntax, 2usize)
    }
    pub fn sized(&self) -> Option<L4gSizedClause> {
        support::node(&self.syntax, 3usize)
    }
    pub fn using(&self) -> Option<AnyL4gDeclaratorUsing> {
        support::node(&self.syntax, 4usize)
    }
}
impl Serialize for L4gDeclarator {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gDeclaratorFields {
    pub name: SyntaxResult<L4gNameBinding>,
    pub size: Option<L4gSizeClause>,
    pub dimensions: L4gDimensionList,
    pub sized: Option<L4gSizedClause>,
    pub using: Option<AnyL4gDeclaratorUsing>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gDimension {
    pub(crate) syntax: SyntaxNode,
}
impl L4gDimension {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gDimensionFields {
        L4gDimensionFields {
            l_paren_token: self.l_paren_token(),
            bounds: self.bounds(),
            r_paren_token: self.r_paren_token(),
        }
    }
    pub fn l_paren_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn bounds(&self) -> L4gDimensionBoundList {
        support::list(&self.syntax, 1usize)
    }
    pub fn r_paren_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 2usize)
    }
}
impl Serialize for L4gDimension {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gDimensionFields {
    pub l_paren_token: SyntaxResult<SyntaxToken>,
    pub bounds: L4gDimensionBoundList,
    pub r_paren_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gDynamicCallTarget {
    pub(crate) syntax: SyntaxNode,
}
impl L4gDynamicCallTarget {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gDynamicCallTargetFields {
        L4gDynamicCallTargetFields {
            eq_token: self.eq_token(),
            value: self.value(),
        }
    }
    pub fn eq_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn value(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gDynamicCallTarget {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gDynamicCallTargetFields {
    pub eq_token: SyntaxResult<SyntaxToken>,
    pub value: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gDynamicFileName {
    pub(crate) syntax: SyntaxNode,
}
impl L4gDynamicFileName {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gDynamicFileNameFields {
        L4gDynamicFileNameFields {
            eq_token: self.eq_token(),
            value: self.value(),
        }
    }
    pub fn eq_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn value(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gDynamicFileName {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gDynamicFileNameFields {
    pub eq_token: SyntaxResult<SyntaxToken>,
    pub value: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gDynamicFuncExpression {
    pub(crate) syntax: SyntaxNode,
}
impl L4gDynamicFuncExpression {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gDynamicFuncExpressionFields {
        L4gDynamicFuncExpressionFields {
            keyword: self.keyword(),
            eq_token: self.eq_token(),
            target: self.target(),
            with_token: self.with_token(),
            arguments: self.arguments(),
        }
    }
    pub fn keyword(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn eq_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn target(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 2usize)
    }
    pub fn with_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 3usize)
    }
    pub fn arguments(&self) -> Option<L4gArguments> {
        support::node(&self.syntax, 4usize)
    }
}
impl Serialize for L4gDynamicFuncExpression {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gDynamicFuncExpressionFields {
    pub keyword: SyntaxResult<SyntaxToken>,
    pub eq_token: SyntaxResult<SyntaxToken>,
    pub target: SyntaxResult<AnyL4gExpression>,
    pub with_token: Option<SyntaxToken>,
    pub arguments: Option<L4gArguments>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gDynamicUsingClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gDynamicUsingClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gDynamicUsingClauseFields {
        L4gDynamicUsingClauseFields {
            using_token: self.using_token(),
            eq_token: self.eq_token(),
            value: self.value(),
        }
    }
    pub fn using_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn eq_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn value(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gDynamicUsingClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gDynamicUsingClauseFields {
    pub using_token: SyntaxResult<SyntaxToken>,
    pub eq_token: SyntaxResult<SyntaxToken>,
    pub value: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gElseClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gElseClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gElseClauseFields {
        L4gElseClauseFields {
            else_token: self.else_token(),
            body: self.body(),
        }
    }
    pub fn else_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn body(&self) -> L4gStatementList {
        support::list(&self.syntax, 1usize)
    }
}
impl Serialize for L4gElseClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gElseClauseFields {
    pub else_token: SyntaxResult<SyntaxToken>,
    pub body: L4gStatementList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gElsifClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gElsifClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gElsifClauseFields {
        L4gElsifClauseFields {
            elsif_token: self.elsif_token(),
            condition: self.condition(),
            then_token: self.then_token(),
            body: self.body(),
        }
    }
    pub fn elsif_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn condition(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
    pub fn then_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 2usize)
    }
    pub fn body(&self) -> L4gStatementList {
        support::list(&self.syntax, 3usize)
    }
}
impl Serialize for L4gElsifClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gElsifClauseFields {
    pub elsif_token: SyntaxResult<SyntaxToken>,
    pub condition: SyntaxResult<AnyL4gExpression>,
    pub then_token: Option<SyntaxToken>,
    pub body: L4gStatementList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gEndStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gEndStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gEndStatementFields {
        L4gEndStatementFields {
            end_token: self.end_token(),
            value: self.value(),
        }
    }
    pub fn end_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn value(&self) -> Option<AnyL4gExpression> {
        support::node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gEndStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gEndStatementFields {
    pub end_token: SyntaxResult<SyntaxToken>,
    pub value: Option<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gExpressionStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gExpressionStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gExpressionStatementFields {
        L4gExpressionStatementFields {
            expression: self.expression(),
        }
    }
    pub fn expression(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 0usize)
    }
}
impl Serialize for L4gExpressionStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gExpressionStatementFields {
    pub expression: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gFieldReference {
    pub(crate) syntax: SyntaxNode,
}
impl L4gFieldReference {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gFieldReferenceFields {
        L4gFieldReferenceFields {
            class: self.class(),
            field: self.field(),
        }
    }
    pub fn class(&self) -> SyntaxResult<L4gClassReference> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn field(&self) -> SyntaxResult<L4gLiteralName> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gFieldReference {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gFieldReferenceFields {
    pub class: SyntaxResult<L4gClassReference>,
    pub field: SyntaxResult<L4gLiteralName>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gFileColumn {
    pub(crate) syntax: SyntaxNode,
}
impl L4gFileColumn {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gFileColumnFields {
        L4gFileColumnFields {
            ty: self.ty(),
            declarator: self.declarator(),
        }
    }
    pub fn ty(&self) -> SyntaxResult<L4gType> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn declarator(&self) -> SyntaxResult<L4gDeclarator> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gFileColumn {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gFileColumnFields {
    pub ty: SyntaxResult<L4gType>,
    pub declarator: SyntaxResult<L4gDeclarator>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gFileColumnsDeclarationStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gFileColumnsDeclarationStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gFileColumnsDeclarationStatementFields {
        L4gFileColumnsDeclarationStatementFields {
            scope: self.scope(),
            file_token: self.file_token(),
            l_paren_token: self.l_paren_token(),
            columns: self.columns(),
            r_paren_token: self.r_paren_token(),
            source: self.source(),
            alias: self.alias(),
        }
    }
    pub fn scope(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn file_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn l_paren_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 2usize)
    }
    pub fn columns(&self) -> L4gFileColumnList {
        support::list(&self.syntax, 3usize)
    }
    pub fn r_paren_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 4usize)
    }
    pub fn source(&self) -> Option<AnyL4gFileSource> {
        support::node(&self.syntax, 5usize)
    }
    pub fn alias(&self) -> Option<L4gAsAliasClause> {
        support::node(&self.syntax, 6usize)
    }
}
impl Serialize for L4gFileColumnsDeclarationStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gFileColumnsDeclarationStatementFields {
    pub scope: SyntaxResult<SyntaxToken>,
    pub file_token: SyntaxResult<SyntaxToken>,
    pub l_paren_token: SyntaxResult<SyntaxToken>,
    pub columns: L4gFileColumnList,
    pub r_paren_token: SyntaxResult<SyntaxToken>,
    pub source: Option<AnyL4gFileSource>,
    pub alias: Option<L4gAsAliasClause>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gFileDeclarationStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gFileDeclarationStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gFileDeclarationStatementFields {
        L4gFileDeclarationStatementFields {
            scope: self.scope(),
            file_token: self.file_token(),
            declarators: self.declarators(),
            clauses: self.clauses(),
        }
    }
    pub fn scope(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn file_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn declarators(&self) -> L4gFileDeclaratorList {
        support::list(&self.syntax, 2usize)
    }
    pub fn clauses(&self) -> L4gClauseList {
        support::list(&self.syntax, 3usize)
    }
}
impl Serialize for L4gFileDeclarationStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gFileDeclarationStatementFields {
    pub scope: SyntaxResult<SyntaxToken>,
    pub file_token: SyntaxResult<SyntaxToken>,
    pub declarators: L4gFileDeclaratorList,
    pub clauses: L4gClauseList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gFileDeclarator {
    pub(crate) syntax: SyntaxNode,
}
impl L4gFileDeclarator {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gFileDeclaratorFields {
        L4gFileDeclaratorFields {
            name: self.name(),
            alias: self.alias(),
        }
    }
    pub fn name(&self) -> Option<AnyL4gFileName> {
        support::node(&self.syntax, 0usize)
    }
    pub fn alias(&self) -> Option<L4gAliasBinding> {
        support::node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gFileDeclarator {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gFileDeclaratorFields {
    pub name: Option<AnyL4gFileName>,
    pub alias: Option<L4gAliasBinding>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gFileNameColumn {
    pub(crate) syntax: SyntaxNode,
}
impl L4gFileNameColumn {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gFileNameColumnFields {
        L4gFileNameColumnFields { name: self.name() }
    }
    pub fn name(&self) -> SyntaxResult<L4gNameBinding> {
        support::required_node(&self.syntax, 0usize)
    }
}
impl Serialize for L4gFileNameColumn {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gFileNameColumnFields {
    pub name: SyntaxResult<L4gNameBinding>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gFileSourceClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gFileSourceClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gFileSourceClauseFields {
        L4gFileSourceClauseFields {
            from_token: self.from_token(),
            variable_token: self.variable_token(),
            variables: self.variables(),
        }
    }
    pub fn from_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn variable_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn variables(&self) -> L4gExpressionList {
        support::list(&self.syntax, 2usize)
    }
}
impl Serialize for L4gFileSourceClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gFileSourceClauseFields {
    pub from_token: SyntaxResult<SyntaxToken>,
    pub variable_token: SyntaxResult<SyntaxToken>,
    pub variables: L4gExpressionList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gFileSystemSourceClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gFileSystemSourceClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gFileSystemSourceClauseFields {
        L4gFileSystemSourceClauseFields {
            from_token: self.from_token(),
            system: self.system(),
            command: self.command(),
        }
    }
    pub fn from_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn system(&self) -> SyntaxResult<L4gLiteralName> {
        support::required_node(&self.syntax, 1usize)
    }
    pub fn command(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gFileSystemSourceClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gFileSystemSourceClauseFields {
    pub from_token: SyntaxResult<SyntaxToken>,
    pub system: SyntaxResult<L4gLiteralName>,
    pub command: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gForColumn {
    pub(crate) syntax: SyntaxNode,
}
impl L4gForColumn {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gForColumnFields {
        L4gForColumnFields {
            ty: self.ty(),
            declarator: self.declarator(),
        }
    }
    pub fn ty(&self) -> SyntaxResult<L4gType> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn declarator(&self) -> SyntaxResult<L4gDeclarator> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gForColumn {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gForColumnFields {
    pub ty: SyntaxResult<L4gType>,
    pub declarator: SyntaxResult<L4gDeclarator>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gForColumns {
    pub(crate) syntax: SyntaxNode,
}
impl L4gForColumns {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gForColumnsFields {
        L4gForColumnsFields {
            l_paren_token: self.l_paren_token(),
            columns: self.columns(),
            r_paren_token: self.r_paren_token(),
        }
    }
    pub fn l_paren_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn columns(&self) -> L4gForColumnList {
        support::list(&self.syntax, 1usize)
    }
    pub fn r_paren_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 2usize)
    }
}
impl Serialize for L4gForColumns {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gForColumnsFields {
    pub l_paren_token: SyntaxResult<SyntaxToken>,
    pub columns: L4gForColumnList,
    pub r_paren_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gForIndexHeader {
    pub(crate) syntax: SyntaxNode,
}
impl L4gForIndexHeader {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gForIndexHeaderFields {
        L4gForIndexHeaderFields {
            variable: self.variable(),
            eq_token: self.eq_token(),
            start: self.start(),
            to: self.to(),
            step: self.step(),
        }
    }
    pub fn variable(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn eq_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn start(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 2usize)
    }
    pub fn to(&self) -> Option<L4gToClause> {
        support::node(&self.syntax, 3usize)
    }
    pub fn step(&self) -> Option<L4gStepClause> {
        support::node(&self.syntax, 4usize)
    }
}
impl Serialize for L4gForIndexHeader {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gForIndexHeaderFields {
    pub variable: SyntaxResult<AnyL4gExpression>,
    pub eq_token: SyntaxResult<SyntaxToken>,
    pub start: SyntaxResult<AnyL4gExpression>,
    pub to: Option<L4gToClause>,
    pub step: Option<L4gStepClause>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gForKeyHeader {
    pub(crate) syntax: SyntaxNode,
}
impl L4gForKeyHeader {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gForKeyHeaderFields {
        L4gForKeyHeaderFields {
            key: self.key(),
            mode: self.mode(),
            clauses: self.clauses(),
        }
    }
    pub fn key(&self) -> Option<AnyL4gExpression> {
        support::node(&self.syntax, 0usize)
    }
    pub fn mode(&self) -> Option<L4gReadMode> {
        support::node(&self.syntax, 1usize)
    }
    pub fn clauses(&self) -> L4gClauseList {
        support::list(&self.syntax, 2usize)
    }
}
impl Serialize for L4gForKeyHeader {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gForKeyHeaderFields {
    pub key: Option<AnyL4gExpression>,
    pub mode: Option<L4gReadMode>,
    pub clauses: L4gClauseList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gForListHeader {
    pub(crate) syntax: SyntaxNode,
}
impl L4gForListHeader {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gForListHeaderFields {
        L4gForListHeaderFields {
            variable: self.variable(),
            eq_token: self.eq_token(),
            values: self.values(),
        }
    }
    pub fn variable(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn eq_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn values(&self) -> L4gExpressionList {
        support::list(&self.syntax, 2usize)
    }
}
impl Serialize for L4gForListHeader {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gForListHeaderFields {
    pub variable: SyntaxResult<AnyL4gExpression>,
    pub eq_token: SyntaxResult<SyntaxToken>,
    pub values: L4gExpressionList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gForSqlHeader {
    pub(crate) syntax: SyntaxNode,
}
impl L4gForSqlHeader {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gForSqlHeaderFields {
        L4gForSqlHeaderFields {
            columns: self.columns(),
            clauses: self.clauses(),
        }
    }
    pub fn columns(&self) -> SyntaxResult<L4gForColumns> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn clauses(&self) -> L4gClauseList {
        support::list(&self.syntax, 1usize)
    }
}
impl Serialize for L4gForSqlHeader {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gForSqlHeaderFields {
    pub columns: SyntaxResult<L4gForColumns>,
    pub clauses: L4gClauseList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gForStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gForStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gForStatementFields {
        L4gForStatementFields {
            for_token: self.for_token(),
            header: self.header(),
            body: self.body(),
            next_clause: self.next_clause(),
        }
    }
    pub fn for_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn header(&self) -> SyntaxResult<AnyL4gForHeader> {
        support::required_node(&self.syntax, 1usize)
    }
    pub fn body(&self) -> L4gStatementList {
        support::list(&self.syntax, 2usize)
    }
    pub fn next_clause(&self) -> Option<L4gNextClause> {
        support::node(&self.syntax, 3usize)
    }
}
impl Serialize for L4gForStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gForStatementFields {
    pub for_token: SyntaxResult<SyntaxToken>,
    pub header: SyntaxResult<AnyL4gForHeader>,
    pub body: L4gStatementList,
    pub next_clause: Option<L4gNextClause>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gFromClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gFromClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gFromClauseFields {
        L4gFromClauseFields {
            from_token: self.from_token(),
            eq_token: self.eq_token(),
            value: self.value(),
        }
    }
    pub fn from_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn eq_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 1usize)
    }
    pub fn value(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gFromClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gFromClauseFields {
    pub from_token: SyntaxResult<SyntaxToken>,
    pub eq_token: Option<SyntaxToken>,
    pub value: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gFuncExpression {
    pub(crate) syntax: SyntaxNode,
}
impl L4gFuncExpression {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gFuncExpressionFields {
        L4gFuncExpressionFields {
            keyword: self.keyword(),
            name: self.name(),
            arguments: self.arguments(),
        }
    }
    pub fn keyword(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn name(&self) -> SyntaxResult<L4gQualifiedName> {
        support::required_node(&self.syntax, 1usize)
    }
    pub fn arguments(&self) -> Option<L4gArguments> {
        support::node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gFuncExpression {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gFuncExpressionFields {
    pub keyword: SyntaxResult<SyntaxToken>,
    pub name: SyntaxResult<L4gQualifiedName>,
    pub arguments: Option<L4gArguments>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gGosubStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gGosubStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gGosubStatementFields {
        L4gGosubStatementFields {
            gosub_token: self.gosub_token(),
            label: self.label(),
            from: self.from(),
        }
    }
    pub fn gosub_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn label(&self) -> SyntaxResult<L4gLabelReference> {
        support::required_node(&self.syntax, 1usize)
    }
    pub fn from(&self) -> Option<L4gFromClause> {
        support::node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gGosubStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gGosubStatementFields {
    pub gosub_token: SyntaxResult<SyntaxToken>,
    pub label: SyntaxResult<L4gLabelReference>,
    pub from: Option<L4gFromClause>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gGotoStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gGotoStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gGotoStatementFields {
        L4gGotoStatementFields {
            goto_token: self.goto_token(),
            label: self.label(),
            from: self.from(),
        }
    }
    pub fn goto_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn label(&self) -> SyntaxResult<L4gLabelReference> {
        support::required_node(&self.syntax, 1usize)
    }
    pub fn from(&self) -> Option<L4gFromClause> {
        support::node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gGotoStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gGotoStatementFields {
    pub goto_token: SyntaxResult<SyntaxToken>,
    pub label: SyntaxResult<L4gLabelReference>,
    pub from: Option<L4gFromClause>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gHandlerTitle {
    pub(crate) syntax: SyntaxNode,
}
impl L4gHandlerTitle {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gHandlerTitleFields {
        L4gHandlerTitleFields {
            titled_token: self.titled_token(),
            value: self.value(),
        }
    }
    pub fn titled_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn value(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gHandlerTitle {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gHandlerTitleFields {
    pub titled_token: SyntaxResult<SyntaxToken>,
    pub value: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gIfStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gIfStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gIfStatementFields {
        L4gIfStatementFields {
            if_token: self.if_token(),
            condition: self.condition(),
            then_token: self.then_token(),
            body: self.body(),
            elsif_clauses: self.elsif_clauses(),
            else_clause: self.else_clause(),
            endif_token: self.endif_token(),
        }
    }
    pub fn if_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn condition(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
    pub fn then_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 2usize)
    }
    pub fn body(&self) -> L4gStatementList {
        support::list(&self.syntax, 3usize)
    }
    pub fn elsif_clauses(&self) -> L4gElsifClauseList {
        support::list(&self.syntax, 4usize)
    }
    pub fn else_clause(&self) -> Option<L4gElseClause> {
        support::node(&self.syntax, 5usize)
    }
    pub fn endif_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 6usize)
    }
}
impl Serialize for L4gIfStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gIfStatementFields {
    pub if_token: SyntaxResult<SyntaxToken>,
    pub condition: SyntaxResult<AnyL4gExpression>,
    pub then_token: Option<SyntaxToken>,
    pub body: L4gStatementList,
    pub elsif_clauses: L4gElsifClauseList,
    pub else_clause: Option<L4gElseClause>,
    pub endif_token: Option<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gJavaBridgeCallExpression {
    pub(crate) syntax: SyntaxNode,
}
impl L4gJavaBridgeCallExpression {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gJavaBridgeCallExpressionFields {
        L4gJavaBridgeCallExpressionFields {
            keyword_token: self.keyword_token(),
            eq_token: self.eq_token(),
            target: self.target(),
            using: self.using(),
            with_token: self.with_token(),
            arguments: self.arguments(),
        }
    }
    pub fn keyword_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn eq_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn target(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 2usize)
    }
    pub fn using(&self) -> Option<L4gUsingClause> {
        support::node(&self.syntax, 3usize)
    }
    pub fn with_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 4usize)
    }
    pub fn arguments(&self) -> Option<L4gArguments> {
        support::node(&self.syntax, 5usize)
    }
}
impl Serialize for L4gJavaBridgeCallExpression {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gJavaBridgeCallExpressionFields {
    pub keyword_token: SyntaxResult<SyntaxToken>,
    pub eq_token: SyntaxResult<SyntaxToken>,
    pub target: SyntaxResult<AnyL4gExpression>,
    pub using: Option<L4gUsingClause>,
    pub with_token: Option<SyntaxToken>,
    pub arguments: Option<L4gArguments>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gKeyValueExpression {
    pub(crate) syntax: SyntaxNode,
}
impl L4gKeyValueExpression {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gKeyValueExpressionFields {
        L4gKeyValueExpressionFields {
            items: self.items(),
        }
    }
    pub fn items(&self) -> L4gKeyValueList {
        support::list(&self.syntax, 0usize)
    }
}
impl Serialize for L4gKeyValueExpression {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gKeyValueExpressionFields {
    pub items: L4gKeyValueList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gLabelBinding {
    pub(crate) syntax: SyntaxNode,
}
impl L4gLabelBinding {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gLabelBindingFields {
        L4gLabelBindingFields {
            value_token: self.value_token(),
        }
    }
    pub fn value_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
}
impl Serialize for L4gLabelBinding {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gLabelBindingFields {
    pub value_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gLabelBlock {
    pub(crate) syntax: SyntaxNode,
}
impl L4gLabelBlock {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gLabelBlockFields {
        L4gLabelBlockFields {
            label: self.label(),
            body: self.body(),
        }
    }
    pub fn label(&self) -> SyntaxResult<L4gLabelStatement> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn body(&self) -> L4gStatementList {
        support::list(&self.syntax, 1usize)
    }
}
impl Serialize for L4gLabelBlock {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gLabelBlockFields {
    pub label: SyntaxResult<L4gLabelStatement>,
    pub body: L4gStatementList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gLabelReference {
    pub(crate) syntax: SyntaxNode,
}
impl L4gLabelReference {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gLabelReferenceFields {
        L4gLabelReferenceFields {
            value_token: self.value_token(),
        }
    }
    pub fn value_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
}
impl Serialize for L4gLabelReference {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gLabelReferenceFields {
    pub value_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gLabelStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gLabelStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gLabelStatementFields {
        L4gLabelStatementFields {
            label: self.label(),
        }
    }
    pub fn label(&self) -> SyntaxResult<L4gLabelBinding> {
        support::required_node(&self.syntax, 0usize)
    }
}
impl Serialize for L4gLabelStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gLabelStatementFields {
    pub label: SyntaxResult<L4gLabelBinding>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gLegacyAllocGroup {
    pub(crate) syntax: SyntaxNode,
}
impl L4gLegacyAllocGroup {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gLegacyAllocGroupFields {
        L4gLegacyAllocGroupFields {
            eq_token: self.eq_token(),
            group: self.group(),
            comma_token: self.comma_token(),
        }
    }
    pub fn eq_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn group(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
    pub fn comma_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 2usize)
    }
}
impl Serialize for L4gLegacyAllocGroup {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gLegacyAllocGroupFields {
    pub eq_token: SyntaxResult<SyntaxToken>,
    pub group: SyntaxResult<AnyL4gExpression>,
    pub comma_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gLiteralName {
    pub(crate) syntax: SyntaxNode,
}
impl L4gLiteralName {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gLiteralNameFields {
        L4gLiteralNameFields {
            value_token: self.value_token(),
        }
    }
    pub fn value_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
}
impl Serialize for L4gLiteralName {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gLiteralNameFields {
    pub value_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gLockStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gLockStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gLockStatementFields {
        L4gLockStatementFields {
            verb: self.verb(),
            targets: self.targets(),
            eq_token: self.eq_token(),
            value: self.value(),
            clauses: self.clauses(),
        }
    }
    pub fn verb(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn targets(&self) -> L4gExpressionList {
        support::list(&self.syntax, 1usize)
    }
    pub fn eq_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 2usize)
    }
    pub fn value(&self) -> Option<AnyL4gExpression> {
        support::node(&self.syntax, 3usize)
    }
    pub fn clauses(&self) -> L4gClauseList {
        support::list(&self.syntax, 4usize)
    }
}
impl Serialize for L4gLockStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gLockStatementFields {
    pub verb: SyntaxResult<SyntaxToken>,
    pub targets: L4gExpressionList,
    pub eq_token: Option<SyntaxToken>,
    pub value: Option<AnyL4gExpression>,
    pub clauses: L4gClauseList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gMaskDeclarationStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gMaskDeclarationStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gMaskDeclarationStatementFields {
        L4gMaskDeclarationStatementFields {
            scope: self.scope(),
            mask_token: self.mask_token(),
            declarators: self.declarators(),
        }
    }
    pub fn scope(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 0usize)
    }
    pub fn mask_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn declarators(&self) -> L4gMaskDeclaratorList {
        support::list(&self.syntax, 2usize)
    }
}
impl Serialize for L4gMaskDeclarationStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gMaskDeclarationStatementFields {
    pub scope: Option<SyntaxToken>,
    pub mask_token: SyntaxResult<SyntaxToken>,
    pub declarators: L4gMaskDeclaratorList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gMaskDeclarator {
    pub(crate) syntax: SyntaxNode,
}
impl L4gMaskDeclarator {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gMaskDeclaratorFields {
        L4gMaskDeclaratorFields {
            eq_token: self.eq_token(),
            name: self.name(),
            alias: self.alias(),
        }
    }
    pub fn eq_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 0usize)
    }
    pub fn name(&self) -> Option<AnyL4gExpression> {
        support::node(&self.syntax, 1usize)
    }
    pub fn alias(&self) -> Option<L4gAliasBinding> {
        support::node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gMaskDeclarator {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gMaskDeclaratorFields {
    pub eq_token: Option<SyntaxToken>,
    pub name: Option<AnyL4gExpression>,
    pub alias: Option<L4gAliasBinding>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gMemberExpression {
    pub(crate) syntax: SyntaxNode,
}
impl L4gMemberExpression {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gMemberExpressionFields {
        L4gMemberExpressionFields {
            object: self.object(),
            dot_token: self.dot_token(),
            member: self.member(),
        }
    }
    pub fn object(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn dot_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn member(&self) -> SyntaxResult<L4gLiteralName> {
        support::required_node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gMemberExpression {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gMemberExpressionFields {
    pub object: SyntaxResult<AnyL4gExpression>,
    pub dot_token: SyntaxResult<SyntaxToken>,
    pub member: SyntaxResult<L4gLiteralName>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gNameBinding {
    pub(crate) syntax: SyntaxNode,
}
impl L4gNameBinding {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gNameBindingFields {
        L4gNameBindingFields {
            value_token: self.value_token(),
        }
    }
    pub fn value_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
}
impl Serialize for L4gNameBinding {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gNameBindingFields {
    pub value_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gNameReference {
    pub(crate) syntax: SyntaxNode,
}
impl L4gNameReference {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gNameReferenceFields {
        L4gNameReferenceFields {
            value_token: self.value_token(),
        }
    }
    pub fn value_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
}
impl Serialize for L4gNameReference {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gNameReferenceFields {
    pub value_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gNewInstanceExpression {
    pub(crate) syntax: SyntaxNode,
}
impl L4gNewInstanceExpression {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gNewInstanceExpressionFields {
        L4gNewInstanceExpressionFields {
            keyword_token: self.keyword_token(),
            legacy_group: self.legacy_group(),
            class: self.class(),
            arguments: self.arguments(),
            alloc_group: self.alloc_group(),
        }
    }
    pub fn keyword_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn legacy_group(&self) -> Option<L4gLegacyAllocGroup> {
        support::node(&self.syntax, 1usize)
    }
    pub fn class(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 2usize)
    }
    pub fn arguments(&self) -> Option<L4gArguments> {
        support::node(&self.syntax, 3usize)
    }
    pub fn alloc_group(&self) -> Option<L4gAllocGroupClause> {
        support::node(&self.syntax, 4usize)
    }
}
impl Serialize for L4gNewInstanceExpression {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gNewInstanceExpressionFields {
    pub keyword_token: SyntaxResult<SyntaxToken>,
    pub legacy_group: Option<L4gLegacyAllocGroup>,
    pub class: SyntaxResult<AnyL4gExpression>,
    pub arguments: Option<L4gArguments>,
    pub alloc_group: Option<L4gAllocGroupClause>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gNextClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gNextClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gNextClauseFields {
        L4gNextClauseFields {
            next_token: self.next_token(),
            target: self.target(),
        }
    }
    pub fn next_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn target(&self) -> Option<AnyL4gExpression> {
        support::node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gNextClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gNextClauseFields {
    pub next_token: SyntaxResult<SyntaxToken>,
    pub target: Option<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gNumberLiteralExpression {
    pub(crate) syntax: SyntaxNode,
}
impl L4gNumberLiteralExpression {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gNumberLiteralExpressionFields {
        L4gNumberLiteralExpressionFields {
            value_token: self.value_token(),
        }
    }
    pub fn value_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
}
impl Serialize for L4gNumberLiteralExpression {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gNumberLiteralExpressionFields {
    pub value_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gOmittedBound {
    pub(crate) syntax: SyntaxNode,
}
impl L4gOmittedBound {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gOmittedBoundFields {
        L4gOmittedBoundFields {}
    }
}
impl Serialize for L4gOmittedBound {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gOmittedBoundFields {}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gOnErrorStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gOnErrorStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gOnErrorStatementFields {
        L4gOnErrorStatementFields {
            keyword: self.keyword(),
            target: self.target(),
            from: self.from(),
        }
    }
    pub fn keyword(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn target(&self) -> Option<L4gLabelReference> {
        support::node(&self.syntax, 1usize)
    }
    pub fn from(&self) -> Option<L4gFromClause> {
        support::node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gOnErrorStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gOnErrorStatementFields {
    pub keyword: SyntaxResult<SyntaxToken>,
    pub target: Option<L4gLabelReference>,
    pub from: Option<L4gFromClause>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gOnEventCallStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gOnEventCallStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gOnEventCallStatementFields {
        L4gOnEventCallStatementFields {
            scope: self.scope(),
            verb_token: self.verb_token(),
            event: self.event(),
            title: self.title(),
            call_token: self.call_token(),
            name: self.name(),
            arguments: self.arguments(),
            from: self.from(),
        }
    }
    pub fn scope(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 0usize)
    }
    pub fn verb_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn event(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 2usize)
    }
    pub fn title(&self) -> Option<L4gHandlerTitle> {
        support::node(&self.syntax, 3usize)
    }
    pub fn call_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 4usize)
    }
    pub fn name(&self) -> SyntaxResult<L4gNameReference> {
        support::required_node(&self.syntax, 5usize)
    }
    pub fn arguments(&self) -> Option<L4gArguments> {
        support::node(&self.syntax, 6usize)
    }
    pub fn from(&self) -> Option<L4gFromClause> {
        support::node(&self.syntax, 7usize)
    }
}
impl Serialize for L4gOnEventCallStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gOnEventCallStatementFields {
    pub scope: Option<SyntaxToken>,
    pub verb_token: SyntaxResult<SyntaxToken>,
    pub event: SyntaxResult<AnyL4gExpression>,
    pub title: Option<L4gHandlerTitle>,
    pub call_token: SyntaxResult<SyntaxToken>,
    pub name: SyntaxResult<L4gNameReference>,
    pub arguments: Option<L4gArguments>,
    pub from: Option<L4gFromClause>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gOnEventGosubStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gOnEventGosubStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gOnEventGosubStatementFields {
        L4gOnEventGosubStatementFields {
            scope: self.scope(),
            verb_token: self.verb_token(),
            event: self.event(),
            title: self.title(),
            gosub_token: self.gosub_token(),
            label: self.label(),
            from: self.from(),
        }
    }
    pub fn scope(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 0usize)
    }
    pub fn verb_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn event(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 2usize)
    }
    pub fn title(&self) -> Option<L4gHandlerTitle> {
        support::node(&self.syntax, 3usize)
    }
    pub fn gosub_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 4usize)
    }
    pub fn label(&self) -> SyntaxResult<L4gLabelReference> {
        support::required_node(&self.syntax, 5usize)
    }
    pub fn from(&self) -> Option<L4gFromClause> {
        support::node(&self.syntax, 6usize)
    }
}
impl Serialize for L4gOnEventGosubStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gOnEventGosubStatementFields {
    pub scope: Option<SyntaxToken>,
    pub verb_token: SyntaxResult<SyntaxToken>,
    pub event: SyntaxResult<AnyL4gExpression>,
    pub title: Option<L4gHandlerTitle>,
    pub gosub_token: SyntaxResult<SyntaxToken>,
    pub label: SyntaxResult<L4gLabelReference>,
    pub from: Option<L4gFromClause>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gOrderByClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gOrderByClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gOrderByClauseFields {
        L4gOrderByClauseFields {
            order_token: self.order_token(),
            by_token: self.by_token(),
            keys: self.keys(),
            direction: self.direction(),
        }
    }
    pub fn order_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn by_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn keys(&self) -> L4gExpressionList {
        support::list(&self.syntax, 2usize)
    }
    pub fn direction(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 3usize)
    }
}
impl Serialize for L4gOrderByClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gOrderByClauseFields {
    pub order_token: SyntaxResult<SyntaxToken>,
    pub by_token: SyntaxResult<SyntaxToken>,
    pub keys: L4gExpressionList,
    pub direction: Option<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gOrderByKeyClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gOrderByKeyClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gOrderByKeyClauseFields {
        L4gOrderByKeyClauseFields {
            order_token: self.order_token(),
            by_token: self.by_token(),
            key_word_token: self.key_word_token(),
            name_token: self.name_token(),
            arguments: self.arguments(),
            eq_token: self.eq_token(),
            parts: self.parts(),
            direction: self.direction(),
        }
    }
    pub fn order_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn by_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn key_word_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 2usize)
    }
    pub fn name_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 3usize)
    }
    pub fn arguments(&self) -> Option<L4gArguments> {
        support::node(&self.syntax, 4usize)
    }
    pub fn eq_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 5usize)
    }
    pub fn parts(&self) -> L4gOrderKeyPartList {
        support::list(&self.syntax, 6usize)
    }
    pub fn direction(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 7usize)
    }
}
impl Serialize for L4gOrderByKeyClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gOrderByKeyClauseFields {
    pub order_token: SyntaxResult<SyntaxToken>,
    pub by_token: SyntaxResult<SyntaxToken>,
    pub key_word_token: SyntaxResult<SyntaxToken>,
    pub name_token: SyntaxResult<SyntaxToken>,
    pub arguments: Option<L4gArguments>,
    pub eq_token: Option<SyntaxToken>,
    pub parts: L4gOrderKeyPartList,
    pub direction: Option<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gOrderByPartsClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gOrderByPartsClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gOrderByPartsClauseFields {
        L4gOrderByPartsClauseFields {
            order_token: self.order_token(),
            by_token: self.by_token(),
            parts: self.parts(),
        }
    }
    pub fn order_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn by_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn parts(&self) -> L4gOrderKeyPartList {
        support::list(&self.syntax, 2usize)
    }
}
impl Serialize for L4gOrderByPartsClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gOrderByPartsClauseFields {
    pub order_token: SyntaxResult<SyntaxToken>,
    pub by_token: SyntaxResult<SyntaxToken>,
    pub parts: L4gOrderKeyPartList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gOrderKeyPart {
    pub(crate) syntax: SyntaxNode,
}
impl L4gOrderKeyPart {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gOrderKeyPartFields {
        L4gOrderKeyPartFields {
            value: self.value(),
            direction: self.direction(),
        }
    }
    pub fn value(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn direction(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 1usize)
    }
}
impl Serialize for L4gOrderKeyPart {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gOrderKeyPartFields {
    pub value: SyntaxResult<AnyL4gExpression>,
    pub direction: Option<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gOrderWithClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gOrderWithClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gOrderWithClauseFields {
        L4gOrderWithClauseFields {
            order_token: self.order_token(),
            with_token: self.with_token(),
            value: self.value(),
        }
    }
    pub fn order_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn with_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn value(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gOrderWithClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gOrderWithClauseFields {
    pub order_token: SyntaxResult<SyntaxToken>,
    pub with_token: SyntaxResult<SyntaxToken>,
    pub value: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gParameters {
    pub(crate) syntax: SyntaxNode,
}
impl L4gParameters {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gParametersFields {
        L4gParametersFields {
            l_paren_token: self.l_paren_token(),
            parameters: self.parameters(),
            r_paren_token: self.r_paren_token(),
        }
    }
    pub fn l_paren_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn parameters(&self) -> L4gParameterList {
        support::list(&self.syntax, 1usize)
    }
    pub fn r_paren_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 2usize)
    }
}
impl Serialize for L4gParameters {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gParametersFields {
    pub l_paren_token: SyntaxResult<SyntaxToken>,
    pub parameters: L4gParameterList,
    pub r_paren_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gParenthesizedExpression {
    pub(crate) syntax: SyntaxNode,
}
impl L4gParenthesizedExpression {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gParenthesizedExpressionFields {
        L4gParenthesizedExpressionFields {
            l_paren_token: self.l_paren_token(),
            expression: self.expression(),
            r_paren_token: self.r_paren_token(),
        }
    }
    pub fn l_paren_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn expression(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
    pub fn r_paren_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 2usize)
    }
}
impl Serialize for L4gParenthesizedExpression {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gParenthesizedExpressionFields {
    pub l_paren_token: SyntaxResult<SyntaxToken>,
    pub expression: SyntaxResult<AnyL4gExpression>,
    pub r_paren_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gQualifiedName {
    pub(crate) syntax: SyntaxNode,
}
impl L4gQualifiedName {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gQualifiedNameFields {
        L4gQualifiedNameFields {
            parts: self.parts(),
        }
    }
    pub fn parts(&self) -> L4gNamePartList {
        support::list(&self.syntax, 0usize)
    }
}
impl Serialize for L4gQualifiedName {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gQualifiedNameFields {
    pub parts: L4gNamePartList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gRangeExpression {
    pub(crate) syntax: SyntaxNode,
}
impl L4gRangeExpression {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gRangeExpressionFields {
        L4gRangeExpressionFields {
            start: self.start(),
            dot2_token: self.dot2_token(),
            end: self.end(),
        }
    }
    pub fn start(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn dot2_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn end(&self) -> Option<AnyL4gExpression> {
        support::node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gRangeExpression {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gRangeExpressionFields {
    pub start: SyntaxResult<AnyL4gExpression>,
    pub dot2_token: SyntaxResult<SyntaxToken>,
    pub end: Option<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gReadMode {
    pub(crate) syntax: SyntaxNode,
}
impl L4gReadMode {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gReadModeFields {
        L4gReadModeFields {
            value_token: self.value_token(),
        }
    }
    pub fn value_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
}
impl Serialize for L4gReadMode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gReadModeFields {
    pub value_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gRepeatStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gRepeatStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gRepeatStatementFields {
        L4gRepeatStatementFields {
            repeat_token: self.repeat_token(),
            body: self.body(),
            until_clause: self.until_clause(),
        }
    }
    pub fn repeat_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn body(&self) -> L4gStatementList {
        support::list(&self.syntax, 1usize)
    }
    pub fn until_clause(&self) -> Option<L4gUntilClause> {
        support::node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gRepeatStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gRepeatStatementFields {
    pub repeat_token: SyntaxResult<SyntaxToken>,
    pub body: L4gStatementList,
    pub until_clause: Option<L4gUntilClause>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gReturnStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gReturnStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gReturnStatementFields {
        L4gReturnStatementFields {
            return_token: self.return_token(),
            value: self.value(),
        }
    }
    pub fn return_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn value(&self) -> Option<AnyL4gExpression> {
        support::node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gReturnStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gReturnStatementFields {
    pub return_token: SyntaxResult<SyntaxToken>,
    pub value: Option<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gRoot {
    pub(crate) syntax: SyntaxNode,
}
impl L4gRoot {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gRootFields {
        L4gRootFields {
            bom_token: self.bom_token(),
            statements: self.statements(),
            eof_token: self.eof_token(),
        }
    }
    pub fn bom_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 0usize)
    }
    pub fn statements(&self) -> L4gStatementList {
        support::list(&self.syntax, 1usize)
    }
    pub fn eof_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 2usize)
    }
}
impl Serialize for L4gRoot {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gRootFields {
    pub bom_token: Option<SyntaxToken>,
    pub statements: L4gStatementList,
    pub eof_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gSizeClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gSizeClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gSizeClauseFields {
        L4gSizeClauseFields {
            l_paren_token: self.l_paren_token(),
            size: self.size(),
            r_paren_token: self.r_paren_token(),
        }
    }
    pub fn l_paren_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn size(&self) -> Option<AnyL4gExpression> {
        support::node(&self.syntax, 1usize)
    }
    pub fn r_paren_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 2usize)
    }
}
impl Serialize for L4gSizeClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gSizeClauseFields {
    pub l_paren_token: SyntaxResult<SyntaxToken>,
    pub size: Option<AnyL4gExpression>,
    pub r_paren_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gSizedClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gSizedClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gSizedClauseFields {
        L4gSizedClauseFields {
            sized_token: self.sized_token(),
            size: self.size(),
        }
    }
    pub fn sized_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn size(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gSizedClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gSizedClauseFields {
    pub sized_token: SyntaxResult<SyntaxToken>,
    pub size: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gSqlClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gSqlClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gSqlClauseFields {
        L4gSqlClauseFields {
            sql_token: self.sql_token(),
            value: self.value(),
        }
    }
    pub fn sql_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn value(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gSqlClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gSqlClauseFields {
    pub sql_token: SyntaxResult<SyntaxToken>,
    pub value: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gStatementSeparator {
    pub(crate) syntax: SyntaxNode,
}
impl L4gStatementSeparator {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gStatementSeparatorFields {
        L4gStatementSeparatorFields {
            value_token: self.value_token(),
        }
    }
    pub fn value_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
}
impl Serialize for L4gStatementSeparator {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gStatementSeparatorFields {
    pub value_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gStepClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gStepClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gStepClauseFields {
        L4gStepClauseFields {
            step_token: self.step_token(),
            value: self.value(),
        }
    }
    pub fn step_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn value(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gStepClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gStepClauseFields {
    pub step_token: SyntaxResult<SyntaxToken>,
    pub value: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gStringLiteralExpression {
    pub(crate) syntax: SyntaxNode,
}
impl L4gStringLiteralExpression {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gStringLiteralExpressionFields {
        L4gStringLiteralExpressionFields {
            value_token: self.value_token(),
        }
    }
    pub fn value_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
}
impl Serialize for L4gStringLiteralExpression {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gStringLiteralExpressionFields {
    pub value_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gSubprogStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gSubprogStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gSubprogStatementFields {
        L4gSubprogStatementFields {
            keyword: self.keyword(),
            name: self.name(),
            parameters: self.parameters(),
            body: self.body(),
            end: self.end(),
        }
    }
    pub fn keyword(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn name(&self) -> SyntaxResult<L4gNameBinding> {
        support::required_node(&self.syntax, 1usize)
    }
    pub fn parameters(&self) -> Option<L4gParameters> {
        support::node(&self.syntax, 2usize)
    }
    pub fn body(&self) -> L4gStatementList {
        support::list(&self.syntax, 3usize)
    }
    pub fn end(&self) -> Option<L4gEndStatement> {
        support::node(&self.syntax, 4usize)
    }
}
impl Serialize for L4gSubprogStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gSubprogStatementFields {
    pub keyword: SyntaxResult<SyntaxToken>,
    pub name: SyntaxResult<L4gNameBinding>,
    pub parameters: Option<L4gParameters>,
    pub body: L4gStatementList,
    pub end: Option<L4gEndStatement>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gTitledStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gTitledStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gTitledStatementFields {
        L4gTitledStatementFields {
            titled_token: self.titled_token(),
            mask: self.mask(),
            value: self.value(),
        }
    }
    pub fn titled_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn mask(&self) -> SyntaxResult<L4gAliasBinding> {
        support::required_node(&self.syntax, 1usize)
    }
    pub fn value(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gTitledStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gTitledStatementFields {
    pub titled_token: SyntaxResult<SyntaxToken>,
    pub mask: SyntaxResult<L4gAliasBinding>,
    pub value: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gToClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gToClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gToClauseFields {
        L4gToClauseFields {
            to_token: self.to_token(),
            value: self.value(),
        }
    }
    pub fn to_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn value(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gToClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gToClauseFields {
    pub to_token: SyntaxResult<SyntaxToken>,
    pub value: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gTransactionBlock {
    pub(crate) syntax: SyntaxNode,
}
impl L4gTransactionBlock {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gTransactionBlockFields {
        L4gTransactionBlockFields {
            begin: self.begin(),
            body: self.body(),
            end: self.end(),
        }
    }
    pub fn begin(&self) -> SyntaxResult<L4gDatabaseStatement> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn body(&self) -> L4gStatementList {
        support::list(&self.syntax, 1usize)
    }
    pub fn end(&self) -> Option<L4gDatabaseStatement> {
        support::node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gTransactionBlock {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gTransactionBlockFields {
    pub begin: SyntaxResult<L4gDatabaseStatement>,
    pub body: L4gStatementList,
    pub end: Option<L4gDatabaseStatement>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gType {
    pub(crate) syntax: SyntaxNode,
}
impl L4gType {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gTypeFields {
        L4gTypeFields {
            value_token: self.value_token(),
        }
    }
    pub fn value_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
}
impl Serialize for L4gType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gTypeFields {
    pub value_token: SyntaxResult<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gTypedDeclarationStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gTypedDeclarationStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gTypedDeclarationStatementFields {
        L4gTypedDeclarationStatementFields {
            ty: self.ty(),
            declarators: self.declarators(),
        }
    }
    pub fn ty(&self) -> SyntaxResult<L4gType> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn declarators(&self) -> L4gDeclaratorList {
        support::list(&self.syntax, 1usize)
    }
}
impl Serialize for L4gTypedDeclarationStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gTypedDeclarationStatementFields {
    pub ty: SyntaxResult<L4gType>,
    pub declarators: L4gDeclaratorList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gUnaryExpression {
    pub(crate) syntax: SyntaxNode,
}
impl L4gUnaryExpression {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gUnaryExpressionFields {
        L4gUnaryExpressionFields {
            operator: self.operator(),
            argument: self.argument(),
        }
    }
    pub fn operator(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn argument(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gUnaryExpression {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gUnaryExpressionFields {
    pub operator: SyntaxResult<SyntaxToken>,
    pub argument: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gUntilClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gUntilClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gUntilClauseFields {
        L4gUntilClauseFields {
            until_token: self.until_token(),
            condition: self.condition(),
        }
    }
    pub fn until_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn condition(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gUntilClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gUntilClauseFields {
    pub until_token: SyntaxResult<SyntaxToken>,
    pub condition: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gUsingClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gUsingClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gUsingClauseFields {
        L4gUsingClauseFields {
            using_token: self.using_token(),
            operands: self.operands(),
        }
    }
    pub fn using_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn operands(&self) -> L4gExpressionList {
        support::list(&self.syntax, 1usize)
    }
}
impl Serialize for L4gUsingClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gUsingClauseFields {
    pub using_token: SyntaxResult<SyntaxToken>,
    pub operands: L4gExpressionList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gWhenClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gWhenClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gWhenClauseFields {
        L4gWhenClauseFields {
            when_token: self.when_token(),
            values: self.values(),
            body: self.body(),
        }
    }
    pub fn when_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn values(&self) -> L4gExpressionList {
        support::list(&self.syntax, 1usize)
    }
    pub fn body(&self) -> L4gStatementList {
        support::list(&self.syntax, 2usize)
    }
}
impl Serialize for L4gWhenClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gWhenClauseFields {
    pub when_token: SyntaxResult<SyntaxToken>,
    pub values: L4gExpressionList,
    pub body: L4gStatementList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gWhenDefaultClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gWhenDefaultClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gWhenDefaultClauseFields {
        L4gWhenDefaultClauseFields {
            when_token: self.when_token(),
            default_token: self.default_token(),
            body: self.body(),
        }
    }
    pub fn when_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 0usize)
    }
    pub fn default_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn body(&self) -> L4gStatementList {
        support::list(&self.syntax, 2usize)
    }
}
impl Serialize for L4gWhenDefaultClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gWhenDefaultClauseFields {
    pub when_token: Option<SyntaxToken>,
    pub default_token: SyntaxResult<SyntaxToken>,
    pub body: L4gStatementList,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gWhereClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gWhereClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gWhereClauseFields {
        L4gWhereClauseFields {
            where_token: self.where_token(),
            condition: self.condition(),
        }
    }
    pub fn where_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn condition(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
}
impl Serialize for L4gWhereClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gWhereClauseFields {
    pub where_token: SyntaxResult<SyntaxToken>,
    pub condition: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gWhileStatement {
    pub(crate) syntax: SyntaxNode,
}
impl L4gWhileStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gWhileStatementFields {
        L4gWhileStatementFields {
            while_token: self.while_token(),
            condition: self.condition(),
            body: self.body(),
            wend_token: self.wend_token(),
        }
    }
    pub fn while_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn condition(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 1usize)
    }
    pub fn body(&self) -> L4gStatementList {
        support::list(&self.syntax, 2usize)
    }
    pub fn wend_token(&self) -> Option<SyntaxToken> {
        support::token(&self.syntax, 3usize)
    }
}
impl Serialize for L4gWhileStatement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gWhileStatementFields {
    pub while_token: SyntaxResult<SyntaxToken>,
    pub condition: SyntaxResult<AnyL4gExpression>,
    pub body: L4gStatementList,
    pub wend_token: Option<SyntaxToken>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gWithAssignment {
    pub(crate) syntax: SyntaxNode,
}
impl L4gWithAssignment {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gWithAssignmentFields {
        L4gWithAssignmentFields {
            target: self.target(),
            operator: self.operator(),
            value: self.value(),
        }
    }
    pub fn target(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 0usize)
    }
    pub fn operator(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 1usize)
    }
    pub fn value(&self) -> SyntaxResult<AnyL4gExpression> {
        support::required_node(&self.syntax, 2usize)
    }
}
impl Serialize for L4gWithAssignment {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gWithAssignmentFields {
    pub target: SyntaxResult<AnyL4gExpression>,
    pub operator: SyntaxResult<SyntaxToken>,
    pub value: SyntaxResult<AnyL4gExpression>,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct L4gWithClause {
    pub(crate) syntax: SyntaxNode,
}
impl L4gWithClause {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn as_fields(&self) -> L4gWithClauseFields {
        L4gWithClauseFields {
            with_token: self.with_token(),
            operands: self.operands(),
        }
    }
    pub fn with_token(&self) -> SyntaxResult<SyntaxToken> {
        support::required_token(&self.syntax, 0usize)
    }
    pub fn operands(&self) -> L4gWithOperandList {
        support::list(&self.syntax, 1usize)
    }
}
impl Serialize for L4gWithClause {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_fields().serialize(serializer)
    }
}
#[derive(Serialize)]
pub struct L4gWithClauseFields {
    pub with_token: SyntaxResult<SyntaxToken>,
    pub operands: L4gWithOperandList,
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gCallTarget {
    L4gDynamicCallTarget(L4gDynamicCallTarget),
    L4gNameReference(L4gNameReference),
}
impl AnyL4gCallTarget {
    pub fn as_l4g_dynamic_call_target(&self) -> Option<&L4gDynamicCallTarget> {
        match &self {
            Self::L4gDynamicCallTarget(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_name_reference(&self) -> Option<&L4gNameReference> {
        match &self {
            Self::L4gNameReference(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gCaseClause {
    L4gWhenClause(L4gWhenClause),
    L4gWhenDefaultClause(L4gWhenDefaultClause),
}
impl AnyL4gCaseClause {
    pub fn as_l4g_when_clause(&self) -> Option<&L4gWhenClause> {
        match &self {
            Self::L4gWhenClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_when_default_clause(&self) -> Option<&L4gWhenDefaultClause> {
        match &self {
            Self::L4gWhenDefaultClause(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gClause {
    L4gAsClause(L4gAsClause),
    L4gDatabaseKey(L4gDatabaseKey),
    L4gFromClause(L4gFromClause),
    L4gOrderByClause(L4gOrderByClause),
    L4gOrderByKeyClause(L4gOrderByKeyClause),
    L4gOrderByPartsClause(L4gOrderByPartsClause),
    L4gOrderWithClause(L4gOrderWithClause),
    L4gSqlClause(L4gSqlClause),
    L4gStepClause(L4gStepClause),
    L4gToClause(L4gToClause),
    L4gUsingClause(L4gUsingClause),
    L4gWhereClause(L4gWhereClause),
    L4gWithClause(L4gWithClause),
}
impl AnyL4gClause {
    pub fn as_l4g_as_clause(&self) -> Option<&L4gAsClause> {
        match &self {
            Self::L4gAsClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_database_key(&self) -> Option<&L4gDatabaseKey> {
        match &self {
            Self::L4gDatabaseKey(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_from_clause(&self) -> Option<&L4gFromClause> {
        match &self {
            Self::L4gFromClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_order_by_clause(&self) -> Option<&L4gOrderByClause> {
        match &self {
            Self::L4gOrderByClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_order_by_key_clause(&self) -> Option<&L4gOrderByKeyClause> {
        match &self {
            Self::L4gOrderByKeyClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_order_by_parts_clause(&self) -> Option<&L4gOrderByPartsClause> {
        match &self {
            Self::L4gOrderByPartsClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_order_with_clause(&self) -> Option<&L4gOrderWithClause> {
        match &self {
            Self::L4gOrderWithClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_sql_clause(&self) -> Option<&L4gSqlClause> {
        match &self {
            Self::L4gSqlClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_step_clause(&self) -> Option<&L4gStepClause> {
        match &self {
            Self::L4gStepClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_to_clause(&self) -> Option<&L4gToClause> {
        match &self {
            Self::L4gToClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_using_clause(&self) -> Option<&L4gUsingClause> {
        match &self {
            Self::L4gUsingClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_where_clause(&self) -> Option<&L4gWhereClause> {
        match &self {
            Self::L4gWhereClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_with_clause(&self) -> Option<&L4gWithClause> {
        match &self {
            Self::L4gWithClause(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gCommandArgument {
    AnyL4gExpression(AnyL4gExpression),
    L4gCommandClause(L4gCommandClause),
    L4gCommandPunctuation(L4gCommandPunctuation),
}
impl AnyL4gCommandArgument {
    pub fn as_any_l4g_expression(&self) -> Option<&AnyL4gExpression> {
        match &self {
            Self::AnyL4gExpression(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_command_clause(&self) -> Option<&L4gCommandClause> {
        match &self {
            Self::L4gCommandClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_command_punctuation(&self) -> Option<&L4gCommandPunctuation> {
        match &self {
            Self::L4gCommandPunctuation(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gControlClause {
    L4gAsAliasClause(L4gAsAliasClause),
    L4gControlBoxClause(L4gControlBoxClause),
    L4gControlFolderClause(L4gControlFolderClause),
    L4gControlMaskClause(L4gControlMaskClause),
    L4gControlWithClause(L4gControlWithClause),
    L4gControlWordClause(L4gControlWordClause),
    L4gFromClause(L4gFromClause),
}
impl AnyL4gControlClause {
    pub fn as_l4g_as_alias_clause(&self) -> Option<&L4gAsAliasClause> {
        match &self {
            Self::L4gAsAliasClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_control_box_clause(&self) -> Option<&L4gControlBoxClause> {
        match &self {
            Self::L4gControlBoxClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_control_folder_clause(&self) -> Option<&L4gControlFolderClause> {
        match &self {
            Self::L4gControlFolderClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_control_mask_clause(&self) -> Option<&L4gControlMaskClause> {
        match &self {
            Self::L4gControlMaskClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_control_with_clause(&self) -> Option<&L4gControlWithClause> {
        match &self {
            Self::L4gControlWithClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_control_word_clause(&self) -> Option<&L4gControlWordClause> {
        match &self {
            Self::L4gControlWordClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_from_clause(&self) -> Option<&L4gFromClause> {
        match &self {
            Self::L4gFromClause(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gDeclarator {
    L4gBogusDeclarator(L4gBogusDeclarator),
    L4gDeclarator(L4gDeclarator),
}
impl AnyL4gDeclarator {
    pub fn as_l4g_bogus_declarator(&self) -> Option<&L4gBogusDeclarator> {
        match &self {
            Self::L4gBogusDeclarator(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_declarator(&self) -> Option<&L4gDeclarator> {
        match &self {
            Self::L4gDeclarator(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gDeclaratorUsing {
    L4gDynamicUsingClause(L4gDynamicUsingClause),
    L4gUsingClause(L4gUsingClause),
}
impl AnyL4gDeclaratorUsing {
    pub fn as_l4g_dynamic_using_clause(&self) -> Option<&L4gDynamicUsingClause> {
        match &self {
            Self::L4gDynamicUsingClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_using_clause(&self) -> Option<&L4gUsingClause> {
        match &self {
            Self::L4gUsingClause(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gDimensionBound {
    AnyL4gExpression(AnyL4gExpression),
    L4gOmittedBound(L4gOmittedBound),
}
impl AnyL4gDimensionBound {
    pub fn as_any_l4g_expression(&self) -> Option<&AnyL4gExpression> {
        match &self {
            Self::AnyL4gExpression(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_omitted_bound(&self) -> Option<&L4gOmittedBound> {
        match &self {
            Self::L4gOmittedBound(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gExpression {
    L4gBinaryExpression(L4gBinaryExpression),
    L4gBogusExpression(L4gBogusExpression),
    L4gCallExpression(L4gCallExpression),
    L4gClassReference(L4gClassReference),
    L4gDateLiteralExpression(L4gDateLiteralExpression),
    L4gDynamicFuncExpression(L4gDynamicFuncExpression),
    L4gFieldReference(L4gFieldReference),
    L4gFuncExpression(L4gFuncExpression),
    L4gJavaBridgeCallExpression(L4gJavaBridgeCallExpression),
    L4gKeyValueExpression(L4gKeyValueExpression),
    L4gLabelReference(L4gLabelReference),
    L4gMemberExpression(L4gMemberExpression),
    L4gNameReference(L4gNameReference),
    L4gNewInstanceExpression(L4gNewInstanceExpression),
    L4gNumberLiteralExpression(L4gNumberLiteralExpression),
    L4gParenthesizedExpression(L4gParenthesizedExpression),
    L4gRangeExpression(L4gRangeExpression),
    L4gStringLiteralExpression(L4gStringLiteralExpression),
    L4gUnaryExpression(L4gUnaryExpression),
}
impl AnyL4gExpression {
    pub fn as_l4g_binary_expression(&self) -> Option<&L4gBinaryExpression> {
        match &self {
            Self::L4gBinaryExpression(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_bogus_expression(&self) -> Option<&L4gBogusExpression> {
        match &self {
            Self::L4gBogusExpression(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_call_expression(&self) -> Option<&L4gCallExpression> {
        match &self {
            Self::L4gCallExpression(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_class_reference(&self) -> Option<&L4gClassReference> {
        match &self {
            Self::L4gClassReference(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_date_literal_expression(&self) -> Option<&L4gDateLiteralExpression> {
        match &self {
            Self::L4gDateLiteralExpression(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_dynamic_func_expression(&self) -> Option<&L4gDynamicFuncExpression> {
        match &self {
            Self::L4gDynamicFuncExpression(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_field_reference(&self) -> Option<&L4gFieldReference> {
        match &self {
            Self::L4gFieldReference(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_func_expression(&self) -> Option<&L4gFuncExpression> {
        match &self {
            Self::L4gFuncExpression(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_java_bridge_call_expression(&self) -> Option<&L4gJavaBridgeCallExpression> {
        match &self {
            Self::L4gJavaBridgeCallExpression(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_key_value_expression(&self) -> Option<&L4gKeyValueExpression> {
        match &self {
            Self::L4gKeyValueExpression(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_label_reference(&self) -> Option<&L4gLabelReference> {
        match &self {
            Self::L4gLabelReference(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_member_expression(&self) -> Option<&L4gMemberExpression> {
        match &self {
            Self::L4gMemberExpression(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_name_reference(&self) -> Option<&L4gNameReference> {
        match &self {
            Self::L4gNameReference(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_new_instance_expression(&self) -> Option<&L4gNewInstanceExpression> {
        match &self {
            Self::L4gNewInstanceExpression(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_number_literal_expression(&self) -> Option<&L4gNumberLiteralExpression> {
        match &self {
            Self::L4gNumberLiteralExpression(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_parenthesized_expression(&self) -> Option<&L4gParenthesizedExpression> {
        match &self {
            Self::L4gParenthesizedExpression(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_range_expression(&self) -> Option<&L4gRangeExpression> {
        match &self {
            Self::L4gRangeExpression(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_string_literal_expression(&self) -> Option<&L4gStringLiteralExpression> {
        match &self {
            Self::L4gStringLiteralExpression(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_unary_expression(&self) -> Option<&L4gUnaryExpression> {
        match &self {
            Self::L4gUnaryExpression(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gFileColumn {
    L4gBogusFileColumn(L4gBogusFileColumn),
    L4gFileColumn(L4gFileColumn),
    L4gFileNameColumn(L4gFileNameColumn),
}
impl AnyL4gFileColumn {
    pub fn as_l4g_bogus_file_column(&self) -> Option<&L4gBogusFileColumn> {
        match &self {
            Self::L4gBogusFileColumn(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_file_column(&self) -> Option<&L4gFileColumn> {
        match &self {
            Self::L4gFileColumn(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_file_name_column(&self) -> Option<&L4gFileNameColumn> {
        match &self {
            Self::L4gFileNameColumn(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gFileDeclarator {
    L4gBogusFileDeclarator(L4gBogusFileDeclarator),
    L4gFileDeclarator(L4gFileDeclarator),
}
impl AnyL4gFileDeclarator {
    pub fn as_l4g_bogus_file_declarator(&self) -> Option<&L4gBogusFileDeclarator> {
        match &self {
            Self::L4gBogusFileDeclarator(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_file_declarator(&self) -> Option<&L4gFileDeclarator> {
        match &self {
            Self::L4gFileDeclarator(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gFileName {
    L4gDynamicFileName(L4gDynamicFileName),
    L4gLiteralName(L4gLiteralName),
    L4gQualifiedName(L4gQualifiedName),
    L4gStringLiteralExpression(L4gStringLiteralExpression),
}
impl AnyL4gFileName {
    pub fn as_l4g_dynamic_file_name(&self) -> Option<&L4gDynamicFileName> {
        match &self {
            Self::L4gDynamicFileName(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_literal_name(&self) -> Option<&L4gLiteralName> {
        match &self {
            Self::L4gLiteralName(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_qualified_name(&self) -> Option<&L4gQualifiedName> {
        match &self {
            Self::L4gQualifiedName(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_string_literal_expression(&self) -> Option<&L4gStringLiteralExpression> {
        match &self {
            Self::L4gStringLiteralExpression(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gFileSource {
    L4gFileSourceClause(L4gFileSourceClause),
    L4gFileSystemSourceClause(L4gFileSystemSourceClause),
}
impl AnyL4gFileSource {
    pub fn as_l4g_file_source_clause(&self) -> Option<&L4gFileSourceClause> {
        match &self {
            Self::L4gFileSourceClause(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_file_system_source_clause(&self) -> Option<&L4gFileSystemSourceClause> {
        match &self {
            Self::L4gFileSystemSourceClause(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gForColumn {
    L4gBogusForColumn(L4gBogusForColumn),
    L4gForColumn(L4gForColumn),
}
impl AnyL4gForColumn {
    pub fn as_l4g_bogus_for_column(&self) -> Option<&L4gBogusForColumn> {
        match &self {
            Self::L4gBogusForColumn(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_for_column(&self) -> Option<&L4gForColumn> {
        match &self {
            Self::L4gForColumn(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gForHeader {
    L4gForIndexHeader(L4gForIndexHeader),
    L4gForKeyHeader(L4gForKeyHeader),
    L4gForListHeader(L4gForListHeader),
    L4gForSqlHeader(L4gForSqlHeader),
}
impl AnyL4gForHeader {
    pub fn as_l4g_for_index_header(&self) -> Option<&L4gForIndexHeader> {
        match &self {
            Self::L4gForIndexHeader(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_for_key_header(&self) -> Option<&L4gForKeyHeader> {
        match &self {
            Self::L4gForKeyHeader(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_for_list_header(&self) -> Option<&L4gForListHeader> {
        match &self {
            Self::L4gForListHeader(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_for_sql_header(&self) -> Option<&L4gForSqlHeader> {
        match &self {
            Self::L4gForSqlHeader(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gMaskDeclarator {
    L4gBogusMaskDeclarator(L4gBogusMaskDeclarator),
    L4gMaskDeclarator(L4gMaskDeclarator),
}
impl AnyL4gMaskDeclarator {
    pub fn as_l4g_bogus_mask_declarator(&self) -> Option<&L4gBogusMaskDeclarator> {
        match &self {
            Self::L4gBogusMaskDeclarator(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_mask_declarator(&self) -> Option<&L4gMaskDeclarator> {
        match &self {
            Self::L4gMaskDeclarator(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gNamePart {
    L4gBogusNamePart(L4gBogusNamePart),
    L4gLiteralName(L4gLiteralName),
}
impl AnyL4gNamePart {
    pub fn as_l4g_bogus_name_part(&self) -> Option<&L4gBogusNamePart> {
        match &self {
            Self::L4gBogusNamePart(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_literal_name(&self) -> Option<&L4gLiteralName> {
        match &self {
            Self::L4gLiteralName(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gParameter {
    L4gBogusParameter(L4gBogusParameter),
    L4gNameBinding(L4gNameBinding),
}
impl AnyL4gParameter {
    pub fn as_l4g_bogus_parameter(&self) -> Option<&L4gBogusParameter> {
        match &self {
            Self::L4gBogusParameter(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_name_binding(&self) -> Option<&L4gNameBinding> {
        match &self {
            Self::L4gNameBinding(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gStatement {
    L4gAssignmentStatement(L4gAssignmentStatement),
    L4gBogusStatement(L4gBogusStatement),
    L4gCallStatement(L4gCallStatement),
    L4gCaseStatement(L4gCaseStatement),
    L4gCommandStatement(L4gCommandStatement),
    L4gControlDeclarationStatement(L4gControlDeclarationStatement),
    L4gDatabaseStatement(L4gDatabaseStatement),
    L4gDeclarationStatement(L4gDeclarationStatement),
    L4gEndStatement(L4gEndStatement),
    L4gExpressionStatement(L4gExpressionStatement),
    L4gFileColumnsDeclarationStatement(L4gFileColumnsDeclarationStatement),
    L4gFileDeclarationStatement(L4gFileDeclarationStatement),
    L4gForStatement(L4gForStatement),
    L4gGosubStatement(L4gGosubStatement),
    L4gGotoStatement(L4gGotoStatement),
    L4gIfStatement(L4gIfStatement),
    L4gLabelBlock(L4gLabelBlock),
    L4gLabelStatement(L4gLabelStatement),
    L4gLockStatement(L4gLockStatement),
    L4gMaskDeclarationStatement(L4gMaskDeclarationStatement),
    L4gOnErrorStatement(L4gOnErrorStatement),
    L4gOnEventCallStatement(L4gOnEventCallStatement),
    L4gOnEventGosubStatement(L4gOnEventGosubStatement),
    L4gRepeatStatement(L4gRepeatStatement),
    L4gReturnStatement(L4gReturnStatement),
    L4gStatementSeparator(L4gStatementSeparator),
    L4gSubprogStatement(L4gSubprogStatement),
    L4gTitledStatement(L4gTitledStatement),
    L4gTransactionBlock(L4gTransactionBlock),
    L4gTypedDeclarationStatement(L4gTypedDeclarationStatement),
    L4gWhileStatement(L4gWhileStatement),
}
impl AnyL4gStatement {
    pub fn as_l4g_assignment_statement(&self) -> Option<&L4gAssignmentStatement> {
        match &self {
            Self::L4gAssignmentStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_bogus_statement(&self) -> Option<&L4gBogusStatement> {
        match &self {
            Self::L4gBogusStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_call_statement(&self) -> Option<&L4gCallStatement> {
        match &self {
            Self::L4gCallStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_case_statement(&self) -> Option<&L4gCaseStatement> {
        match &self {
            Self::L4gCaseStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_command_statement(&self) -> Option<&L4gCommandStatement> {
        match &self {
            Self::L4gCommandStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_control_declaration_statement(&self) -> Option<&L4gControlDeclarationStatement> {
        match &self {
            Self::L4gControlDeclarationStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_database_statement(&self) -> Option<&L4gDatabaseStatement> {
        match &self {
            Self::L4gDatabaseStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_declaration_statement(&self) -> Option<&L4gDeclarationStatement> {
        match &self {
            Self::L4gDeclarationStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_end_statement(&self) -> Option<&L4gEndStatement> {
        match &self {
            Self::L4gEndStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_expression_statement(&self) -> Option<&L4gExpressionStatement> {
        match &self {
            Self::L4gExpressionStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_file_columns_declaration_statement(
        &self,
    ) -> Option<&L4gFileColumnsDeclarationStatement> {
        match &self {
            Self::L4gFileColumnsDeclarationStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_file_declaration_statement(&self) -> Option<&L4gFileDeclarationStatement> {
        match &self {
            Self::L4gFileDeclarationStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_for_statement(&self) -> Option<&L4gForStatement> {
        match &self {
            Self::L4gForStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_gosub_statement(&self) -> Option<&L4gGosubStatement> {
        match &self {
            Self::L4gGosubStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_goto_statement(&self) -> Option<&L4gGotoStatement> {
        match &self {
            Self::L4gGotoStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_if_statement(&self) -> Option<&L4gIfStatement> {
        match &self {
            Self::L4gIfStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_label_block(&self) -> Option<&L4gLabelBlock> {
        match &self {
            Self::L4gLabelBlock(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_label_statement(&self) -> Option<&L4gLabelStatement> {
        match &self {
            Self::L4gLabelStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_lock_statement(&self) -> Option<&L4gLockStatement> {
        match &self {
            Self::L4gLockStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_mask_declaration_statement(&self) -> Option<&L4gMaskDeclarationStatement> {
        match &self {
            Self::L4gMaskDeclarationStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_on_error_statement(&self) -> Option<&L4gOnErrorStatement> {
        match &self {
            Self::L4gOnErrorStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_on_event_call_statement(&self) -> Option<&L4gOnEventCallStatement> {
        match &self {
            Self::L4gOnEventCallStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_on_event_gosub_statement(&self) -> Option<&L4gOnEventGosubStatement> {
        match &self {
            Self::L4gOnEventGosubStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_repeat_statement(&self) -> Option<&L4gRepeatStatement> {
        match &self {
            Self::L4gRepeatStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_return_statement(&self) -> Option<&L4gReturnStatement> {
        match &self {
            Self::L4gReturnStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_statement_separator(&self) -> Option<&L4gStatementSeparator> {
        match &self {
            Self::L4gStatementSeparator(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_subprog_statement(&self) -> Option<&L4gSubprogStatement> {
        match &self {
            Self::L4gSubprogStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_titled_statement(&self) -> Option<&L4gTitledStatement> {
        match &self {
            Self::L4gTitledStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_transaction_block(&self) -> Option<&L4gTransactionBlock> {
        match &self {
            Self::L4gTransactionBlock(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_typed_declaration_statement(&self) -> Option<&L4gTypedDeclarationStatement> {
        match &self {
            Self::L4gTypedDeclarationStatement(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_while_statement(&self) -> Option<&L4gWhileStatement> {
        match &self {
            Self::L4gWhileStatement(item) => Some(item),
            _ => None,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub enum AnyL4gWithOperand {
    AnyL4gExpression(AnyL4gExpression),
    L4gWithAssignment(L4gWithAssignment),
}
impl AnyL4gWithOperand {
    pub fn as_any_l4g_expression(&self) -> Option<&AnyL4gExpression> {
        match &self {
            Self::AnyL4gExpression(item) => Some(item),
            _ => None,
        }
    }
    pub fn as_l4g_with_assignment(&self) -> Option<&L4gWithAssignment> {
        match &self {
            Self::L4gWithAssignment(item) => Some(item),
            _ => None,
        }
    }
}
impl AstNode for L4gAliasBinding {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ALIAS_BINDING as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ALIAS_BINDING
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gAliasBinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gAliasBinding")
                .field(
                    "l_brack_token",
                    &support::DebugSyntaxResult(self.l_brack_token()),
                )
                .field("prefix", &support::DebugOptionalElement(self.prefix()))
                .field("name", &support::DebugOptionalElement(self.name()))
                .field(
                    "r_brack_token",
                    &support::DebugSyntaxResult(self.r_brack_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gAliasBinding").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gAliasBinding> for SyntaxNode {
    fn from(n: L4gAliasBinding) -> Self {
        n.syntax
    }
}
impl From<L4gAliasBinding> for SyntaxElement {
    fn from(n: L4gAliasBinding) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gAliasReference {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ALIAS_REFERENCE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ALIAS_REFERENCE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gAliasReference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gAliasReference")
                .field(
                    "value_token",
                    &support::DebugSyntaxResult(self.value_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gAliasReference").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gAliasReference> for SyntaxNode {
    fn from(n: L4gAliasReference) -> Self {
        n.syntax
    }
}
impl From<L4gAliasReference> for SyntaxElement {
    fn from(n: L4gAliasReference) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gAllocGroupClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ALLOC_GROUP_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ALLOC_GROUP_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gAllocGroupClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gAllocGroupClause")
                .field(
                    "keyword_token",
                    &support::DebugSyntaxResult(self.keyword_token()),
                )
                .field("group", &support::DebugSyntaxResult(self.group()))
                .finish()
        } else {
            f.debug_struct("L4gAllocGroupClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gAllocGroupClause> for SyntaxNode {
    fn from(n: L4gAllocGroupClause) -> Self {
        n.syntax
    }
}
impl From<L4gAllocGroupClause> for SyntaxElement {
    fn from(n: L4gAllocGroupClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gArguments {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ARGUMENTS as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ARGUMENTS
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gArguments {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gArguments")
                .field(
                    "l_paren_token",
                    &support::DebugSyntaxResult(self.l_paren_token()),
                )
                .field("arguments", &self.arguments())
                .field(
                    "r_paren_token",
                    &support::DebugSyntaxResult(self.r_paren_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gArguments").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gArguments> for SyntaxNode {
    fn from(n: L4gArguments) -> Self {
        n.syntax
    }
}
impl From<L4gArguments> for SyntaxElement {
    fn from(n: L4gArguments) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gAsAliasClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_AS_ALIAS_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_AS_ALIAS_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gAsAliasClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gAsAliasClause")
                .field("as_token", &support::DebugSyntaxResult(self.as_token()))
                .field("alias", &support::DebugSyntaxResult(self.alias()))
                .finish()
        } else {
            f.debug_struct("L4gAsAliasClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gAsAliasClause> for SyntaxNode {
    fn from(n: L4gAsAliasClause) -> Self {
        n.syntax
    }
}
impl From<L4gAsAliasClause> for SyntaxElement {
    fn from(n: L4gAsAliasClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gAsClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_AS_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_AS_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gAsClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gAsClause")
                .field("as_token", &support::DebugSyntaxResult(self.as_token()))
                .field("targets", &self.targets())
                .finish()
        } else {
            f.debug_struct("L4gAsClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gAsClause> for SyntaxNode {
    fn from(n: L4gAsClause) -> Self {
        n.syntax
    }
}
impl From<L4gAsClause> for SyntaxElement {
    fn from(n: L4gAsClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gAssignmentStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ASSIGNMENT_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ASSIGNMENT_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gAssignmentStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gAssignmentStatement")
                .field("target", &support::DebugSyntaxResult(self.target()))
                .field("operator", &support::DebugSyntaxResult(self.operator()))
                .field("value", &support::DebugSyntaxResult(self.value()))
                .finish()
        } else {
            f.debug_struct("L4gAssignmentStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gAssignmentStatement> for SyntaxNode {
    fn from(n: L4gAssignmentStatement) -> Self {
        n.syntax
    }
}
impl From<L4gAssignmentStatement> for SyntaxElement {
    fn from(n: L4gAssignmentStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gBinaryExpression {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_BINARY_EXPRESSION as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_BINARY_EXPRESSION
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gBinaryExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gBinaryExpression")
                .field("left", &support::DebugSyntaxResult(self.left()))
                .field("operator", &support::DebugSyntaxResult(self.operator()))
                .field("right", &support::DebugSyntaxResult(self.right()))
                .finish()
        } else {
            f.debug_struct("L4gBinaryExpression").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gBinaryExpression> for SyntaxNode {
    fn from(n: L4gBinaryExpression) -> Self {
        n.syntax
    }
}
impl From<L4gBinaryExpression> for SyntaxElement {
    fn from(n: L4gBinaryExpression) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gCallExpression {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CALL_EXPRESSION as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CALL_EXPRESSION
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gCallExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gCallExpression")
                .field("callee", &support::DebugSyntaxResult(self.callee()))
                .field("arguments", &support::DebugSyntaxResult(self.arguments()))
                .finish()
        } else {
            f.debug_struct("L4gCallExpression").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gCallExpression> for SyntaxNode {
    fn from(n: L4gCallExpression) -> Self {
        n.syntax
    }
}
impl From<L4gCallExpression> for SyntaxElement {
    fn from(n: L4gCallExpression) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gCallStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CALL_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CALL_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gCallStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gCallStatement")
                .field("call_token", &support::DebugSyntaxResult(self.call_token()))
                .field("name", &support::DebugSyntaxResult(self.name()))
                .field(
                    "arguments",
                    &support::DebugOptionalElement(self.arguments()),
                )
                .field("with", &support::DebugOptionalElement(self.with()))
                .field("from", &support::DebugOptionalElement(self.from()))
                .finish()
        } else {
            f.debug_struct("L4gCallStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gCallStatement> for SyntaxNode {
    fn from(n: L4gCallStatement) -> Self {
        n.syntax
    }
}
impl From<L4gCallStatement> for SyntaxElement {
    fn from(n: L4gCallStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gCallWithClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CALL_WITH_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CALL_WITH_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gCallWithClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gCallWithClause")
                .field("with_token", &support::DebugSyntaxResult(self.with_token()))
                .field("arguments", &self.arguments())
                .finish()
        } else {
            f.debug_struct("L4gCallWithClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gCallWithClause> for SyntaxNode {
    fn from(n: L4gCallWithClause) -> Self {
        n.syntax
    }
}
impl From<L4gCallWithClause> for SyntaxElement {
    fn from(n: L4gCallWithClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gCaseStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CASE_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CASE_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gCaseStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gCaseStatement")
                .field("case_token", &support::DebugSyntaxResult(self.case_token()))
                .field("subject", &support::DebugSyntaxResult(self.subject()))
                .field("body", &self.body())
                .field("clauses", &self.clauses())
                .field(
                    "endcase_token",
                    &support::DebugOptionalElement(self.endcase_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gCaseStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gCaseStatement> for SyntaxNode {
    fn from(n: L4gCaseStatement) -> Self {
        n.syntax
    }
}
impl From<L4gCaseStatement> for SyntaxElement {
    fn from(n: L4gCaseStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gClassPrefix {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CLASS_PREFIX as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CLASS_PREFIX
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gClassPrefix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gClassPrefix")
                .field(
                    "value_token",
                    &support::DebugSyntaxResult(self.value_token()),
                )
                .field(
                    "colon_token",
                    &support::DebugSyntaxResult(self.colon_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gClassPrefix").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gClassPrefix> for SyntaxNode {
    fn from(n: L4gClassPrefix) -> Self {
        n.syntax
    }
}
impl From<L4gClassPrefix> for SyntaxElement {
    fn from(n: L4gClassPrefix) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gClassReference {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CLASS_REFERENCE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CLASS_REFERENCE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gClassReference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gClassReference")
                .field(
                    "l_brack_token",
                    &support::DebugSyntaxResult(self.l_brack_token()),
                )
                .field("prefix", &support::DebugOptionalElement(self.prefix()))
                .field("alias", &support::DebugOptionalElement(self.alias()))
                .field(
                    "r_brack_token",
                    &support::DebugSyntaxResult(self.r_brack_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gClassReference").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gClassReference> for SyntaxNode {
    fn from(n: L4gClassReference) -> Self {
        n.syntax
    }
}
impl From<L4gClassReference> for SyntaxElement {
    fn from(n: L4gClassReference) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gCommandClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_COMMAND_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_COMMAND_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gCommandClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gCommandClause")
                .field("keyword", &support::DebugSyntaxResult(self.keyword()))
                .field("operands", &self.operands())
                .finish()
        } else {
            f.debug_struct("L4gCommandClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gCommandClause> for SyntaxNode {
    fn from(n: L4gCommandClause) -> Self {
        n.syntax
    }
}
impl From<L4gCommandClause> for SyntaxElement {
    fn from(n: L4gCommandClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gCommandPunctuation {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_COMMAND_PUNCTUATION as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_COMMAND_PUNCTUATION
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gCommandPunctuation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gCommandPunctuation")
                .field(
                    "value_token",
                    &support::DebugSyntaxResult(self.value_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gCommandPunctuation").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gCommandPunctuation> for SyntaxNode {
    fn from(n: L4gCommandPunctuation) -> Self {
        n.syntax
    }
}
impl From<L4gCommandPunctuation> for SyntaxElement {
    fn from(n: L4gCommandPunctuation) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gCommandStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_COMMAND_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_COMMAND_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gCommandStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gCommandStatement")
                .field("verb", &support::DebugSyntaxResult(self.verb()))
                .field("arguments", &self.arguments())
                .finish()
        } else {
            f.debug_struct("L4gCommandStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gCommandStatement> for SyntaxNode {
    fn from(n: L4gCommandStatement) -> Self {
        n.syntax
    }
}
impl From<L4gCommandStatement> for SyntaxElement {
    fn from(n: L4gCommandStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gControlBoxClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CONTROL_BOX_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CONTROL_BOX_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gControlBoxClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gControlBoxClause")
                .field("word", &support::DebugSyntaxResult(self.word()))
                .field("alias", &support::DebugSyntaxResult(self.alias()))
                .field("source", &support::DebugSyntaxResult(self.source()))
                .field("columns", &self.columns())
                .finish()
        } else {
            f.debug_struct("L4gControlBoxClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gControlBoxClause> for SyntaxNode {
    fn from(n: L4gControlBoxClause) -> Self {
        n.syntax
    }
}
impl From<L4gControlBoxClause> for SyntaxElement {
    fn from(n: L4gControlBoxClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gControlColumn {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CONTROL_COLUMN as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CONTROL_COLUMN
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gControlColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gControlColumn")
                .field("value", &support::DebugSyntaxResult(self.value()))
                .field("using", &support::DebugOptionalElement(self.using()))
                .field("titled", &support::DebugOptionalElement(self.titled()))
                .field(
                    "separator_token",
                    &support::DebugOptionalElement(self.separator_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gControlColumn").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gControlColumn> for SyntaxNode {
    fn from(n: L4gControlColumn) -> Self {
        n.syntax
    }
}
impl From<L4gControlColumn> for SyntaxElement {
    fn from(n: L4gControlColumn) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gControlColumnUsing {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CONTROL_COLUMN_USING as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CONTROL_COLUMN_USING
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gControlColumnUsing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gControlColumnUsing")
                .field(
                    "using_token",
                    &support::DebugSyntaxResult(self.using_token()),
                )
                .field("pattern", &support::DebugSyntaxResult(self.pattern()))
                .finish()
        } else {
            f.debug_struct("L4gControlColumnUsing").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gControlColumnUsing> for SyntaxNode {
    fn from(n: L4gControlColumnUsing) -> Self {
        n.syntax
    }
}
impl From<L4gControlColumnUsing> for SyntaxElement {
    fn from(n: L4gControlColumnUsing) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gControlDeclarationStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CONTROL_DECLARATION_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CONTROL_DECLARATION_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gControlDeclarationStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gControlDeclarationStatement")
                .field(
                    "default_token",
                    &support::DebugOptionalElement(self.default_token()),
                )
                .field("scope", &support::DebugSyntaxResult(self.scope()))
                .field("control", &support::DebugSyntaxResult(self.control()))
                .field("title", &support::DebugOptionalElement(self.title()))
                .field("clauses", &self.clauses())
                .finish()
        } else {
            f.debug_struct("L4gControlDeclarationStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gControlDeclarationStatement> for SyntaxNode {
    fn from(n: L4gControlDeclarationStatement) -> Self {
        n.syntax
    }
}
impl From<L4gControlDeclarationStatement> for SyntaxElement {
    fn from(n: L4gControlDeclarationStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gControlFolderClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CONTROL_FOLDER_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CONTROL_FOLDER_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gControlFolderClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gControlFolderClause")
                .field(
                    "separator_token",
                    &support::DebugOptionalElement(self.separator_token()),
                )
                .field("word", &support::DebugSyntaxResult(self.word()))
                .field("mask", &support::DebugSyntaxResult(self.mask()))
                .finish()
        } else {
            f.debug_struct("L4gControlFolderClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gControlFolderClause> for SyntaxNode {
    fn from(n: L4gControlFolderClause) -> Self {
        n.syntax
    }
}
impl From<L4gControlFolderClause> for SyntaxElement {
    fn from(n: L4gControlFolderClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gControlMaskClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CONTROL_MASK_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CONTROL_MASK_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gControlMaskClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gControlMaskClause")
                .field("mask_token", &support::DebugSyntaxResult(self.mask_token()))
                .field("mask", &support::DebugSyntaxResult(self.mask()))
                .finish()
        } else {
            f.debug_struct("L4gControlMaskClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gControlMaskClause> for SyntaxNode {
    fn from(n: L4gControlMaskClause) -> Self {
        n.syntax
    }
}
impl From<L4gControlMaskClause> for SyntaxElement {
    fn from(n: L4gControlMaskClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gControlWithClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CONTROL_WITH_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CONTROL_WITH_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gControlWithClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gControlWithClause")
                .field("with_token", &support::DebugSyntaxResult(self.with_token()))
                .field("value", &support::DebugSyntaxResult(self.value()))
                .finish()
        } else {
            f.debug_struct("L4gControlWithClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gControlWithClause> for SyntaxNode {
    fn from(n: L4gControlWithClause) -> Self {
        n.syntax
    }
}
impl From<L4gControlWithClause> for SyntaxElement {
    fn from(n: L4gControlWithClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gControlWordClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CONTROL_WORD_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CONTROL_WORD_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gControlWordClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gControlWordClause")
                .field("word", &support::DebugSyntaxResult(self.word()))
                .field("value", &support::DebugSyntaxResult(self.value()))
                .finish()
        } else {
            f.debug_struct("L4gControlWordClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gControlWordClause> for SyntaxNode {
    fn from(n: L4gControlWordClause) -> Self {
        n.syntax
    }
}
impl From<L4gControlWordClause> for SyntaxElement {
    fn from(n: L4gControlWordClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gDatabaseKey {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_DATABASE_KEY as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_DATABASE_KEY
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gDatabaseKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gDatabaseKey")
                .field(
                    "name_token",
                    &support::DebugOptionalElement(self.name_token()),
                )
                .field("eq_token", &support::DebugSyntaxResult(self.eq_token()))
                .field("value", &support::DebugOptionalElement(self.value()))
                .finish()
        } else {
            f.debug_struct("L4gDatabaseKey").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gDatabaseKey> for SyntaxNode {
    fn from(n: L4gDatabaseKey) -> Self {
        n.syntax
    }
}
impl From<L4gDatabaseKey> for SyntaxElement {
    fn from(n: L4gDatabaseKey) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gDatabaseStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_DATABASE_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_DATABASE_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gDatabaseStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gDatabaseStatement")
                .field("verb", &support::DebugSyntaxResult(self.verb()))
                .field("targets", &self.targets())
                .field("mode", &support::DebugOptionalElement(self.mode()))
                .field("clauses", &self.clauses())
                .finish()
        } else {
            f.debug_struct("L4gDatabaseStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gDatabaseStatement> for SyntaxNode {
    fn from(n: L4gDatabaseStatement) -> Self {
        n.syntax
    }
}
impl From<L4gDatabaseStatement> for SyntaxElement {
    fn from(n: L4gDatabaseStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gDateLiteralExpression {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_DATE_LITERAL_EXPRESSION as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_DATE_LITERAL_EXPRESSION
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gDateLiteralExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gDateLiteralExpression")
                .field(
                    "value_token",
                    &support::DebugSyntaxResult(self.value_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gDateLiteralExpression").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gDateLiteralExpression> for SyntaxNode {
    fn from(n: L4gDateLiteralExpression) -> Self {
        n.syntax
    }
}
impl From<L4gDateLiteralExpression> for SyntaxElement {
    fn from(n: L4gDateLiteralExpression) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gDeclarationStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_DECLARATION_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_DECLARATION_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gDeclarationStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gDeclarationStatement")
                .field(
                    "default_token",
                    &support::DebugOptionalElement(self.default_token()),
                )
                .field("scope", &support::DebugSyntaxResult(self.scope()))
                .field("ty", &support::DebugOptionalElement(self.ty()))
                .field("declarators", &self.declarators())
                .finish()
        } else {
            f.debug_struct("L4gDeclarationStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gDeclarationStatement> for SyntaxNode {
    fn from(n: L4gDeclarationStatement) -> Self {
        n.syntax
    }
}
impl From<L4gDeclarationStatement> for SyntaxElement {
    fn from(n: L4gDeclarationStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gDeclarator {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_DECLARATOR as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_DECLARATOR
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gDeclarator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gDeclarator")
                .field("name", &support::DebugSyntaxResult(self.name()))
                .field("size", &support::DebugOptionalElement(self.size()))
                .field("dimensions", &self.dimensions())
                .field("sized", &support::DebugOptionalElement(self.sized()))
                .field("using", &support::DebugOptionalElement(self.using()))
                .finish()
        } else {
            f.debug_struct("L4gDeclarator").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gDeclarator> for SyntaxNode {
    fn from(n: L4gDeclarator) -> Self {
        n.syntax
    }
}
impl From<L4gDeclarator> for SyntaxElement {
    fn from(n: L4gDeclarator) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gDimension {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_DIMENSION as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_DIMENSION
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gDimension {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gDimension")
                .field(
                    "l_paren_token",
                    &support::DebugSyntaxResult(self.l_paren_token()),
                )
                .field("bounds", &self.bounds())
                .field(
                    "r_paren_token",
                    &support::DebugSyntaxResult(self.r_paren_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gDimension").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gDimension> for SyntaxNode {
    fn from(n: L4gDimension) -> Self {
        n.syntax
    }
}
impl From<L4gDimension> for SyntaxElement {
    fn from(n: L4gDimension) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gDynamicCallTarget {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_DYNAMIC_CALL_TARGET as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_DYNAMIC_CALL_TARGET
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gDynamicCallTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gDynamicCallTarget")
                .field("eq_token", &support::DebugSyntaxResult(self.eq_token()))
                .field("value", &support::DebugSyntaxResult(self.value()))
                .finish()
        } else {
            f.debug_struct("L4gDynamicCallTarget").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gDynamicCallTarget> for SyntaxNode {
    fn from(n: L4gDynamicCallTarget) -> Self {
        n.syntax
    }
}
impl From<L4gDynamicCallTarget> for SyntaxElement {
    fn from(n: L4gDynamicCallTarget) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gDynamicFileName {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_DYNAMIC_FILE_NAME as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_DYNAMIC_FILE_NAME
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gDynamicFileName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gDynamicFileName")
                .field("eq_token", &support::DebugSyntaxResult(self.eq_token()))
                .field("value", &support::DebugSyntaxResult(self.value()))
                .finish()
        } else {
            f.debug_struct("L4gDynamicFileName").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gDynamicFileName> for SyntaxNode {
    fn from(n: L4gDynamicFileName) -> Self {
        n.syntax
    }
}
impl From<L4gDynamicFileName> for SyntaxElement {
    fn from(n: L4gDynamicFileName) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gDynamicFuncExpression {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_DYNAMIC_FUNC_EXPRESSION as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_DYNAMIC_FUNC_EXPRESSION
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gDynamicFuncExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gDynamicFuncExpression")
                .field("keyword", &support::DebugSyntaxResult(self.keyword()))
                .field("eq_token", &support::DebugSyntaxResult(self.eq_token()))
                .field("target", &support::DebugSyntaxResult(self.target()))
                .field(
                    "with_token",
                    &support::DebugOptionalElement(self.with_token()),
                )
                .field(
                    "arguments",
                    &support::DebugOptionalElement(self.arguments()),
                )
                .finish()
        } else {
            f.debug_struct("L4gDynamicFuncExpression").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gDynamicFuncExpression> for SyntaxNode {
    fn from(n: L4gDynamicFuncExpression) -> Self {
        n.syntax
    }
}
impl From<L4gDynamicFuncExpression> for SyntaxElement {
    fn from(n: L4gDynamicFuncExpression) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gDynamicUsingClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_DYNAMIC_USING_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_DYNAMIC_USING_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gDynamicUsingClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gDynamicUsingClause")
                .field(
                    "using_token",
                    &support::DebugSyntaxResult(self.using_token()),
                )
                .field("eq_token", &support::DebugSyntaxResult(self.eq_token()))
                .field("value", &support::DebugSyntaxResult(self.value()))
                .finish()
        } else {
            f.debug_struct("L4gDynamicUsingClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gDynamicUsingClause> for SyntaxNode {
    fn from(n: L4gDynamicUsingClause) -> Self {
        n.syntax
    }
}
impl From<L4gDynamicUsingClause> for SyntaxElement {
    fn from(n: L4gDynamicUsingClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gElseClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ELSE_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ELSE_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gElseClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gElseClause")
                .field("else_token", &support::DebugSyntaxResult(self.else_token()))
                .field("body", &self.body())
                .finish()
        } else {
            f.debug_struct("L4gElseClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gElseClause> for SyntaxNode {
    fn from(n: L4gElseClause) -> Self {
        n.syntax
    }
}
impl From<L4gElseClause> for SyntaxElement {
    fn from(n: L4gElseClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gElsifClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ELSIF_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ELSIF_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gElsifClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gElsifClause")
                .field(
                    "elsif_token",
                    &support::DebugSyntaxResult(self.elsif_token()),
                )
                .field("condition", &support::DebugSyntaxResult(self.condition()))
                .field(
                    "then_token",
                    &support::DebugOptionalElement(self.then_token()),
                )
                .field("body", &self.body())
                .finish()
        } else {
            f.debug_struct("L4gElsifClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gElsifClause> for SyntaxNode {
    fn from(n: L4gElsifClause) -> Self {
        n.syntax
    }
}
impl From<L4gElsifClause> for SyntaxElement {
    fn from(n: L4gElsifClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gEndStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_END_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_END_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gEndStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gEndStatement")
                .field("end_token", &support::DebugSyntaxResult(self.end_token()))
                .field("value", &support::DebugOptionalElement(self.value()))
                .finish()
        } else {
            f.debug_struct("L4gEndStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gEndStatement> for SyntaxNode {
    fn from(n: L4gEndStatement) -> Self {
        n.syntax
    }
}
impl From<L4gEndStatement> for SyntaxElement {
    fn from(n: L4gEndStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gExpressionStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_EXPRESSION_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_EXPRESSION_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gExpressionStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gExpressionStatement")
                .field("expression", &support::DebugSyntaxResult(self.expression()))
                .finish()
        } else {
            f.debug_struct("L4gExpressionStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gExpressionStatement> for SyntaxNode {
    fn from(n: L4gExpressionStatement) -> Self {
        n.syntax
    }
}
impl From<L4gExpressionStatement> for SyntaxElement {
    fn from(n: L4gExpressionStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gFieldReference {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FIELD_REFERENCE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FIELD_REFERENCE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gFieldReference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gFieldReference")
                .field("class", &support::DebugSyntaxResult(self.class()))
                .field("field", &support::DebugSyntaxResult(self.field()))
                .finish()
        } else {
            f.debug_struct("L4gFieldReference").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gFieldReference> for SyntaxNode {
    fn from(n: L4gFieldReference) -> Self {
        n.syntax
    }
}
impl From<L4gFieldReference> for SyntaxElement {
    fn from(n: L4gFieldReference) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gFileColumn {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FILE_COLUMN as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FILE_COLUMN
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gFileColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gFileColumn")
                .field("ty", &support::DebugSyntaxResult(self.ty()))
                .field("declarator", &support::DebugSyntaxResult(self.declarator()))
                .finish()
        } else {
            f.debug_struct("L4gFileColumn").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gFileColumn> for SyntaxNode {
    fn from(n: L4gFileColumn) -> Self {
        n.syntax
    }
}
impl From<L4gFileColumn> for SyntaxElement {
    fn from(n: L4gFileColumn) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gFileColumnsDeclarationStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FILE_COLUMNS_DECLARATION_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FILE_COLUMNS_DECLARATION_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gFileColumnsDeclarationStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gFileColumnsDeclarationStatement")
                .field("scope", &support::DebugSyntaxResult(self.scope()))
                .field("file_token", &support::DebugSyntaxResult(self.file_token()))
                .field(
                    "l_paren_token",
                    &support::DebugSyntaxResult(self.l_paren_token()),
                )
                .field("columns", &self.columns())
                .field(
                    "r_paren_token",
                    &support::DebugSyntaxResult(self.r_paren_token()),
                )
                .field("source", &support::DebugOptionalElement(self.source()))
                .field("alias", &support::DebugOptionalElement(self.alias()))
                .finish()
        } else {
            f.debug_struct("L4gFileColumnsDeclarationStatement")
                .finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gFileColumnsDeclarationStatement> for SyntaxNode {
    fn from(n: L4gFileColumnsDeclarationStatement) -> Self {
        n.syntax
    }
}
impl From<L4gFileColumnsDeclarationStatement> for SyntaxElement {
    fn from(n: L4gFileColumnsDeclarationStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gFileDeclarationStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FILE_DECLARATION_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FILE_DECLARATION_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gFileDeclarationStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gFileDeclarationStatement")
                .field("scope", &support::DebugSyntaxResult(self.scope()))
                .field("file_token", &support::DebugSyntaxResult(self.file_token()))
                .field("declarators", &self.declarators())
                .field("clauses", &self.clauses())
                .finish()
        } else {
            f.debug_struct("L4gFileDeclarationStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gFileDeclarationStatement> for SyntaxNode {
    fn from(n: L4gFileDeclarationStatement) -> Self {
        n.syntax
    }
}
impl From<L4gFileDeclarationStatement> for SyntaxElement {
    fn from(n: L4gFileDeclarationStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gFileDeclarator {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FILE_DECLARATOR as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FILE_DECLARATOR
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gFileDeclarator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gFileDeclarator")
                .field("name", &support::DebugOptionalElement(self.name()))
                .field("alias", &support::DebugOptionalElement(self.alias()))
                .finish()
        } else {
            f.debug_struct("L4gFileDeclarator").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gFileDeclarator> for SyntaxNode {
    fn from(n: L4gFileDeclarator) -> Self {
        n.syntax
    }
}
impl From<L4gFileDeclarator> for SyntaxElement {
    fn from(n: L4gFileDeclarator) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gFileNameColumn {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FILE_NAME_COLUMN as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FILE_NAME_COLUMN
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gFileNameColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gFileNameColumn")
                .field("name", &support::DebugSyntaxResult(self.name()))
                .finish()
        } else {
            f.debug_struct("L4gFileNameColumn").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gFileNameColumn> for SyntaxNode {
    fn from(n: L4gFileNameColumn) -> Self {
        n.syntax
    }
}
impl From<L4gFileNameColumn> for SyntaxElement {
    fn from(n: L4gFileNameColumn) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gFileSourceClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FILE_SOURCE_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FILE_SOURCE_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gFileSourceClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gFileSourceClause")
                .field("from_token", &support::DebugSyntaxResult(self.from_token()))
                .field(
                    "variable_token",
                    &support::DebugSyntaxResult(self.variable_token()),
                )
                .field("variables", &self.variables())
                .finish()
        } else {
            f.debug_struct("L4gFileSourceClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gFileSourceClause> for SyntaxNode {
    fn from(n: L4gFileSourceClause) -> Self {
        n.syntax
    }
}
impl From<L4gFileSourceClause> for SyntaxElement {
    fn from(n: L4gFileSourceClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gFileSystemSourceClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FILE_SYSTEM_SOURCE_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FILE_SYSTEM_SOURCE_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gFileSystemSourceClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gFileSystemSourceClause")
                .field("from_token", &support::DebugSyntaxResult(self.from_token()))
                .field("system", &support::DebugSyntaxResult(self.system()))
                .field("command", &support::DebugSyntaxResult(self.command()))
                .finish()
        } else {
            f.debug_struct("L4gFileSystemSourceClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gFileSystemSourceClause> for SyntaxNode {
    fn from(n: L4gFileSystemSourceClause) -> Self {
        n.syntax
    }
}
impl From<L4gFileSystemSourceClause> for SyntaxElement {
    fn from(n: L4gFileSystemSourceClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gForColumn {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FOR_COLUMN as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FOR_COLUMN
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gForColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gForColumn")
                .field("ty", &support::DebugSyntaxResult(self.ty()))
                .field("declarator", &support::DebugSyntaxResult(self.declarator()))
                .finish()
        } else {
            f.debug_struct("L4gForColumn").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gForColumn> for SyntaxNode {
    fn from(n: L4gForColumn) -> Self {
        n.syntax
    }
}
impl From<L4gForColumn> for SyntaxElement {
    fn from(n: L4gForColumn) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gForColumns {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FOR_COLUMNS as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FOR_COLUMNS
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gForColumns {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gForColumns")
                .field(
                    "l_paren_token",
                    &support::DebugSyntaxResult(self.l_paren_token()),
                )
                .field("columns", &self.columns())
                .field(
                    "r_paren_token",
                    &support::DebugSyntaxResult(self.r_paren_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gForColumns").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gForColumns> for SyntaxNode {
    fn from(n: L4gForColumns) -> Self {
        n.syntax
    }
}
impl From<L4gForColumns> for SyntaxElement {
    fn from(n: L4gForColumns) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gForIndexHeader {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FOR_INDEX_HEADER as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FOR_INDEX_HEADER
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gForIndexHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gForIndexHeader")
                .field("variable", &support::DebugSyntaxResult(self.variable()))
                .field("eq_token", &support::DebugSyntaxResult(self.eq_token()))
                .field("start", &support::DebugSyntaxResult(self.start()))
                .field("to", &support::DebugOptionalElement(self.to()))
                .field("step", &support::DebugOptionalElement(self.step()))
                .finish()
        } else {
            f.debug_struct("L4gForIndexHeader").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gForIndexHeader> for SyntaxNode {
    fn from(n: L4gForIndexHeader) -> Self {
        n.syntax
    }
}
impl From<L4gForIndexHeader> for SyntaxElement {
    fn from(n: L4gForIndexHeader) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gForKeyHeader {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FOR_KEY_HEADER as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FOR_KEY_HEADER
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gForKeyHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gForKeyHeader")
                .field("key", &support::DebugOptionalElement(self.key()))
                .field("mode", &support::DebugOptionalElement(self.mode()))
                .field("clauses", &self.clauses())
                .finish()
        } else {
            f.debug_struct("L4gForKeyHeader").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gForKeyHeader> for SyntaxNode {
    fn from(n: L4gForKeyHeader) -> Self {
        n.syntax
    }
}
impl From<L4gForKeyHeader> for SyntaxElement {
    fn from(n: L4gForKeyHeader) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gForListHeader {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FOR_LIST_HEADER as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FOR_LIST_HEADER
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gForListHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gForListHeader")
                .field("variable", &support::DebugSyntaxResult(self.variable()))
                .field("eq_token", &support::DebugSyntaxResult(self.eq_token()))
                .field("values", &self.values())
                .finish()
        } else {
            f.debug_struct("L4gForListHeader").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gForListHeader> for SyntaxNode {
    fn from(n: L4gForListHeader) -> Self {
        n.syntax
    }
}
impl From<L4gForListHeader> for SyntaxElement {
    fn from(n: L4gForListHeader) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gForSqlHeader {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FOR_SQL_HEADER as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FOR_SQL_HEADER
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gForSqlHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gForSqlHeader")
                .field("columns", &support::DebugSyntaxResult(self.columns()))
                .field("clauses", &self.clauses())
                .finish()
        } else {
            f.debug_struct("L4gForSqlHeader").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gForSqlHeader> for SyntaxNode {
    fn from(n: L4gForSqlHeader) -> Self {
        n.syntax
    }
}
impl From<L4gForSqlHeader> for SyntaxElement {
    fn from(n: L4gForSqlHeader) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gForStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FOR_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FOR_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gForStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gForStatement")
                .field("for_token", &support::DebugSyntaxResult(self.for_token()))
                .field("header", &support::DebugSyntaxResult(self.header()))
                .field("body", &self.body())
                .field(
                    "next_clause",
                    &support::DebugOptionalElement(self.next_clause()),
                )
                .finish()
        } else {
            f.debug_struct("L4gForStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gForStatement> for SyntaxNode {
    fn from(n: L4gForStatement) -> Self {
        n.syntax
    }
}
impl From<L4gForStatement> for SyntaxElement {
    fn from(n: L4gForStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gFromClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FROM_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FROM_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gFromClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gFromClause")
                .field("from_token", &support::DebugSyntaxResult(self.from_token()))
                .field("eq_token", &support::DebugOptionalElement(self.eq_token()))
                .field("value", &support::DebugSyntaxResult(self.value()))
                .finish()
        } else {
            f.debug_struct("L4gFromClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gFromClause> for SyntaxNode {
    fn from(n: L4gFromClause) -> Self {
        n.syntax
    }
}
impl From<L4gFromClause> for SyntaxElement {
    fn from(n: L4gFromClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gFuncExpression {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FUNC_EXPRESSION as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FUNC_EXPRESSION
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gFuncExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gFuncExpression")
                .field("keyword", &support::DebugSyntaxResult(self.keyword()))
                .field("name", &support::DebugSyntaxResult(self.name()))
                .field(
                    "arguments",
                    &support::DebugOptionalElement(self.arguments()),
                )
                .finish()
        } else {
            f.debug_struct("L4gFuncExpression").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gFuncExpression> for SyntaxNode {
    fn from(n: L4gFuncExpression) -> Self {
        n.syntax
    }
}
impl From<L4gFuncExpression> for SyntaxElement {
    fn from(n: L4gFuncExpression) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gGosubStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_GOSUB_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_GOSUB_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gGosubStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gGosubStatement")
                .field(
                    "gosub_token",
                    &support::DebugSyntaxResult(self.gosub_token()),
                )
                .field("label", &support::DebugSyntaxResult(self.label()))
                .field("from", &support::DebugOptionalElement(self.from()))
                .finish()
        } else {
            f.debug_struct("L4gGosubStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gGosubStatement> for SyntaxNode {
    fn from(n: L4gGosubStatement) -> Self {
        n.syntax
    }
}
impl From<L4gGosubStatement> for SyntaxElement {
    fn from(n: L4gGosubStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gGotoStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_GOTO_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_GOTO_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gGotoStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gGotoStatement")
                .field("goto_token", &support::DebugSyntaxResult(self.goto_token()))
                .field("label", &support::DebugSyntaxResult(self.label()))
                .field("from", &support::DebugOptionalElement(self.from()))
                .finish()
        } else {
            f.debug_struct("L4gGotoStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gGotoStatement> for SyntaxNode {
    fn from(n: L4gGotoStatement) -> Self {
        n.syntax
    }
}
impl From<L4gGotoStatement> for SyntaxElement {
    fn from(n: L4gGotoStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gHandlerTitle {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_HANDLER_TITLE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_HANDLER_TITLE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gHandlerTitle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gHandlerTitle")
                .field(
                    "titled_token",
                    &support::DebugSyntaxResult(self.titled_token()),
                )
                .field("value", &support::DebugSyntaxResult(self.value()))
                .finish()
        } else {
            f.debug_struct("L4gHandlerTitle").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gHandlerTitle> for SyntaxNode {
    fn from(n: L4gHandlerTitle) -> Self {
        n.syntax
    }
}
impl From<L4gHandlerTitle> for SyntaxElement {
    fn from(n: L4gHandlerTitle) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gIfStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_IF_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_IF_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gIfStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gIfStatement")
                .field("if_token", &support::DebugSyntaxResult(self.if_token()))
                .field("condition", &support::DebugSyntaxResult(self.condition()))
                .field(
                    "then_token",
                    &support::DebugOptionalElement(self.then_token()),
                )
                .field("body", &self.body())
                .field("elsif_clauses", &self.elsif_clauses())
                .field(
                    "else_clause",
                    &support::DebugOptionalElement(self.else_clause()),
                )
                .field(
                    "endif_token",
                    &support::DebugOptionalElement(self.endif_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gIfStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gIfStatement> for SyntaxNode {
    fn from(n: L4gIfStatement) -> Self {
        n.syntax
    }
}
impl From<L4gIfStatement> for SyntaxElement {
    fn from(n: L4gIfStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gJavaBridgeCallExpression {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_JAVA_BRIDGE_CALL_EXPRESSION as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_JAVA_BRIDGE_CALL_EXPRESSION
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gJavaBridgeCallExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gJavaBridgeCallExpression")
                .field(
                    "keyword_token",
                    &support::DebugSyntaxResult(self.keyword_token()),
                )
                .field("eq_token", &support::DebugSyntaxResult(self.eq_token()))
                .field("target", &support::DebugSyntaxResult(self.target()))
                .field("using", &support::DebugOptionalElement(self.using()))
                .field(
                    "with_token",
                    &support::DebugOptionalElement(self.with_token()),
                )
                .field(
                    "arguments",
                    &support::DebugOptionalElement(self.arguments()),
                )
                .finish()
        } else {
            f.debug_struct("L4gJavaBridgeCallExpression").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gJavaBridgeCallExpression> for SyntaxNode {
    fn from(n: L4gJavaBridgeCallExpression) -> Self {
        n.syntax
    }
}
impl From<L4gJavaBridgeCallExpression> for SyntaxElement {
    fn from(n: L4gJavaBridgeCallExpression) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gKeyValueExpression {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_KEY_VALUE_EXPRESSION as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_KEY_VALUE_EXPRESSION
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gKeyValueExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gKeyValueExpression")
                .field("items", &self.items())
                .finish()
        } else {
            f.debug_struct("L4gKeyValueExpression").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gKeyValueExpression> for SyntaxNode {
    fn from(n: L4gKeyValueExpression) -> Self {
        n.syntax
    }
}
impl From<L4gKeyValueExpression> for SyntaxElement {
    fn from(n: L4gKeyValueExpression) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gLabelBinding {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_LABEL_BINDING as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_LABEL_BINDING
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gLabelBinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gLabelBinding")
                .field(
                    "value_token",
                    &support::DebugSyntaxResult(self.value_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gLabelBinding").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gLabelBinding> for SyntaxNode {
    fn from(n: L4gLabelBinding) -> Self {
        n.syntax
    }
}
impl From<L4gLabelBinding> for SyntaxElement {
    fn from(n: L4gLabelBinding) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gLabelBlock {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_LABEL_BLOCK as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_LABEL_BLOCK
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gLabelBlock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gLabelBlock")
                .field("label", &support::DebugSyntaxResult(self.label()))
                .field("body", &self.body())
                .finish()
        } else {
            f.debug_struct("L4gLabelBlock").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gLabelBlock> for SyntaxNode {
    fn from(n: L4gLabelBlock) -> Self {
        n.syntax
    }
}
impl From<L4gLabelBlock> for SyntaxElement {
    fn from(n: L4gLabelBlock) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gLabelReference {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_LABEL_REFERENCE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_LABEL_REFERENCE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gLabelReference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gLabelReference")
                .field(
                    "value_token",
                    &support::DebugSyntaxResult(self.value_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gLabelReference").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gLabelReference> for SyntaxNode {
    fn from(n: L4gLabelReference) -> Self {
        n.syntax
    }
}
impl From<L4gLabelReference> for SyntaxElement {
    fn from(n: L4gLabelReference) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gLabelStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_LABEL_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_LABEL_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gLabelStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gLabelStatement")
                .field("label", &support::DebugSyntaxResult(self.label()))
                .finish()
        } else {
            f.debug_struct("L4gLabelStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gLabelStatement> for SyntaxNode {
    fn from(n: L4gLabelStatement) -> Self {
        n.syntax
    }
}
impl From<L4gLabelStatement> for SyntaxElement {
    fn from(n: L4gLabelStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gLegacyAllocGroup {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_LEGACY_ALLOC_GROUP as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_LEGACY_ALLOC_GROUP
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gLegacyAllocGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gLegacyAllocGroup")
                .field("eq_token", &support::DebugSyntaxResult(self.eq_token()))
                .field("group", &support::DebugSyntaxResult(self.group()))
                .field(
                    "comma_token",
                    &support::DebugSyntaxResult(self.comma_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gLegacyAllocGroup").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gLegacyAllocGroup> for SyntaxNode {
    fn from(n: L4gLegacyAllocGroup) -> Self {
        n.syntax
    }
}
impl From<L4gLegacyAllocGroup> for SyntaxElement {
    fn from(n: L4gLegacyAllocGroup) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gLiteralName {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_LITERAL_NAME as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_LITERAL_NAME
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gLiteralName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gLiteralName")
                .field(
                    "value_token",
                    &support::DebugSyntaxResult(self.value_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gLiteralName").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gLiteralName> for SyntaxNode {
    fn from(n: L4gLiteralName) -> Self {
        n.syntax
    }
}
impl From<L4gLiteralName> for SyntaxElement {
    fn from(n: L4gLiteralName) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gLockStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_LOCK_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_LOCK_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gLockStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gLockStatement")
                .field("verb", &support::DebugSyntaxResult(self.verb()))
                .field("targets", &self.targets())
                .field("eq_token", &support::DebugOptionalElement(self.eq_token()))
                .field("value", &support::DebugOptionalElement(self.value()))
                .field("clauses", &self.clauses())
                .finish()
        } else {
            f.debug_struct("L4gLockStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gLockStatement> for SyntaxNode {
    fn from(n: L4gLockStatement) -> Self {
        n.syntax
    }
}
impl From<L4gLockStatement> for SyntaxElement {
    fn from(n: L4gLockStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gMaskDeclarationStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_MASK_DECLARATION_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_MASK_DECLARATION_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gMaskDeclarationStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gMaskDeclarationStatement")
                .field("scope", &support::DebugOptionalElement(self.scope()))
                .field("mask_token", &support::DebugSyntaxResult(self.mask_token()))
                .field("declarators", &self.declarators())
                .finish()
        } else {
            f.debug_struct("L4gMaskDeclarationStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gMaskDeclarationStatement> for SyntaxNode {
    fn from(n: L4gMaskDeclarationStatement) -> Self {
        n.syntax
    }
}
impl From<L4gMaskDeclarationStatement> for SyntaxElement {
    fn from(n: L4gMaskDeclarationStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gMaskDeclarator {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_MASK_DECLARATOR as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_MASK_DECLARATOR
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gMaskDeclarator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gMaskDeclarator")
                .field("eq_token", &support::DebugOptionalElement(self.eq_token()))
                .field("name", &support::DebugOptionalElement(self.name()))
                .field("alias", &support::DebugOptionalElement(self.alias()))
                .finish()
        } else {
            f.debug_struct("L4gMaskDeclarator").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gMaskDeclarator> for SyntaxNode {
    fn from(n: L4gMaskDeclarator) -> Self {
        n.syntax
    }
}
impl From<L4gMaskDeclarator> for SyntaxElement {
    fn from(n: L4gMaskDeclarator) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gMemberExpression {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_MEMBER_EXPRESSION as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_MEMBER_EXPRESSION
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gMemberExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gMemberExpression")
                .field("object", &support::DebugSyntaxResult(self.object()))
                .field("dot_token", &support::DebugSyntaxResult(self.dot_token()))
                .field("member", &support::DebugSyntaxResult(self.member()))
                .finish()
        } else {
            f.debug_struct("L4gMemberExpression").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gMemberExpression> for SyntaxNode {
    fn from(n: L4gMemberExpression) -> Self {
        n.syntax
    }
}
impl From<L4gMemberExpression> for SyntaxElement {
    fn from(n: L4gMemberExpression) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gNameBinding {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_NAME_BINDING as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_NAME_BINDING
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gNameBinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gNameBinding")
                .field(
                    "value_token",
                    &support::DebugSyntaxResult(self.value_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gNameBinding").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gNameBinding> for SyntaxNode {
    fn from(n: L4gNameBinding) -> Self {
        n.syntax
    }
}
impl From<L4gNameBinding> for SyntaxElement {
    fn from(n: L4gNameBinding) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gNameReference {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_NAME_REFERENCE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_NAME_REFERENCE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gNameReference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gNameReference")
                .field(
                    "value_token",
                    &support::DebugSyntaxResult(self.value_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gNameReference").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gNameReference> for SyntaxNode {
    fn from(n: L4gNameReference) -> Self {
        n.syntax
    }
}
impl From<L4gNameReference> for SyntaxElement {
    fn from(n: L4gNameReference) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gNewInstanceExpression {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_NEW_INSTANCE_EXPRESSION as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_NEW_INSTANCE_EXPRESSION
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gNewInstanceExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gNewInstanceExpression")
                .field(
                    "keyword_token",
                    &support::DebugSyntaxResult(self.keyword_token()),
                )
                .field(
                    "legacy_group",
                    &support::DebugOptionalElement(self.legacy_group()),
                )
                .field("class", &support::DebugSyntaxResult(self.class()))
                .field(
                    "arguments",
                    &support::DebugOptionalElement(self.arguments()),
                )
                .field(
                    "alloc_group",
                    &support::DebugOptionalElement(self.alloc_group()),
                )
                .finish()
        } else {
            f.debug_struct("L4gNewInstanceExpression").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gNewInstanceExpression> for SyntaxNode {
    fn from(n: L4gNewInstanceExpression) -> Self {
        n.syntax
    }
}
impl From<L4gNewInstanceExpression> for SyntaxElement {
    fn from(n: L4gNewInstanceExpression) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gNextClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_NEXT_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_NEXT_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gNextClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gNextClause")
                .field("next_token", &support::DebugSyntaxResult(self.next_token()))
                .field("target", &support::DebugOptionalElement(self.target()))
                .finish()
        } else {
            f.debug_struct("L4gNextClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gNextClause> for SyntaxNode {
    fn from(n: L4gNextClause) -> Self {
        n.syntax
    }
}
impl From<L4gNextClause> for SyntaxElement {
    fn from(n: L4gNextClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gNumberLiteralExpression {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_NUMBER_LITERAL_EXPRESSION as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_NUMBER_LITERAL_EXPRESSION
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gNumberLiteralExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gNumberLiteralExpression")
                .field(
                    "value_token",
                    &support::DebugSyntaxResult(self.value_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gNumberLiteralExpression").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gNumberLiteralExpression> for SyntaxNode {
    fn from(n: L4gNumberLiteralExpression) -> Self {
        n.syntax
    }
}
impl From<L4gNumberLiteralExpression> for SyntaxElement {
    fn from(n: L4gNumberLiteralExpression) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gOmittedBound {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_OMITTED_BOUND as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_OMITTED_BOUND
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gOmittedBound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("L4gOmittedBound").finish()
    }
}
impl From<L4gOmittedBound> for SyntaxNode {
    fn from(n: L4gOmittedBound) -> Self {
        n.syntax
    }
}
impl From<L4gOmittedBound> for SyntaxElement {
    fn from(n: L4gOmittedBound) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gOnErrorStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ON_ERROR_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ON_ERROR_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gOnErrorStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gOnErrorStatement")
                .field("keyword", &support::DebugSyntaxResult(self.keyword()))
                .field("target", &support::DebugOptionalElement(self.target()))
                .field("from", &support::DebugOptionalElement(self.from()))
                .finish()
        } else {
            f.debug_struct("L4gOnErrorStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gOnErrorStatement> for SyntaxNode {
    fn from(n: L4gOnErrorStatement) -> Self {
        n.syntax
    }
}
impl From<L4gOnErrorStatement> for SyntaxElement {
    fn from(n: L4gOnErrorStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gOnEventCallStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ON_EVENT_CALL_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ON_EVENT_CALL_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gOnEventCallStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gOnEventCallStatement")
                .field("scope", &support::DebugOptionalElement(self.scope()))
                .field("verb_token", &support::DebugSyntaxResult(self.verb_token()))
                .field("event", &support::DebugSyntaxResult(self.event()))
                .field("title", &support::DebugOptionalElement(self.title()))
                .field("call_token", &support::DebugSyntaxResult(self.call_token()))
                .field("name", &support::DebugSyntaxResult(self.name()))
                .field(
                    "arguments",
                    &support::DebugOptionalElement(self.arguments()),
                )
                .field("from", &support::DebugOptionalElement(self.from()))
                .finish()
        } else {
            f.debug_struct("L4gOnEventCallStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gOnEventCallStatement> for SyntaxNode {
    fn from(n: L4gOnEventCallStatement) -> Self {
        n.syntax
    }
}
impl From<L4gOnEventCallStatement> for SyntaxElement {
    fn from(n: L4gOnEventCallStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gOnEventGosubStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ON_EVENT_GOSUB_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ON_EVENT_GOSUB_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gOnEventGosubStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gOnEventGosubStatement")
                .field("scope", &support::DebugOptionalElement(self.scope()))
                .field("verb_token", &support::DebugSyntaxResult(self.verb_token()))
                .field("event", &support::DebugSyntaxResult(self.event()))
                .field("title", &support::DebugOptionalElement(self.title()))
                .field(
                    "gosub_token",
                    &support::DebugSyntaxResult(self.gosub_token()),
                )
                .field("label", &support::DebugSyntaxResult(self.label()))
                .field("from", &support::DebugOptionalElement(self.from()))
                .finish()
        } else {
            f.debug_struct("L4gOnEventGosubStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gOnEventGosubStatement> for SyntaxNode {
    fn from(n: L4gOnEventGosubStatement) -> Self {
        n.syntax
    }
}
impl From<L4gOnEventGosubStatement> for SyntaxElement {
    fn from(n: L4gOnEventGosubStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gOrderByClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ORDER_BY_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ORDER_BY_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gOrderByClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gOrderByClause")
                .field(
                    "order_token",
                    &support::DebugSyntaxResult(self.order_token()),
                )
                .field("by_token", &support::DebugSyntaxResult(self.by_token()))
                .field("keys", &self.keys())
                .field(
                    "direction",
                    &support::DebugOptionalElement(self.direction()),
                )
                .finish()
        } else {
            f.debug_struct("L4gOrderByClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gOrderByClause> for SyntaxNode {
    fn from(n: L4gOrderByClause) -> Self {
        n.syntax
    }
}
impl From<L4gOrderByClause> for SyntaxElement {
    fn from(n: L4gOrderByClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gOrderByKeyClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ORDER_BY_KEY_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ORDER_BY_KEY_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gOrderByKeyClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gOrderByKeyClause")
                .field(
                    "order_token",
                    &support::DebugSyntaxResult(self.order_token()),
                )
                .field("by_token", &support::DebugSyntaxResult(self.by_token()))
                .field(
                    "key_word_token",
                    &support::DebugSyntaxResult(self.key_word_token()),
                )
                .field("name_token", &support::DebugSyntaxResult(self.name_token()))
                .field(
                    "arguments",
                    &support::DebugOptionalElement(self.arguments()),
                )
                .field("eq_token", &support::DebugOptionalElement(self.eq_token()))
                .field("parts", &self.parts())
                .field(
                    "direction",
                    &support::DebugOptionalElement(self.direction()),
                )
                .finish()
        } else {
            f.debug_struct("L4gOrderByKeyClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gOrderByKeyClause> for SyntaxNode {
    fn from(n: L4gOrderByKeyClause) -> Self {
        n.syntax
    }
}
impl From<L4gOrderByKeyClause> for SyntaxElement {
    fn from(n: L4gOrderByKeyClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gOrderByPartsClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ORDER_BY_PARTS_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ORDER_BY_PARTS_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gOrderByPartsClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gOrderByPartsClause")
                .field(
                    "order_token",
                    &support::DebugSyntaxResult(self.order_token()),
                )
                .field("by_token", &support::DebugSyntaxResult(self.by_token()))
                .field("parts", &self.parts())
                .finish()
        } else {
            f.debug_struct("L4gOrderByPartsClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gOrderByPartsClause> for SyntaxNode {
    fn from(n: L4gOrderByPartsClause) -> Self {
        n.syntax
    }
}
impl From<L4gOrderByPartsClause> for SyntaxElement {
    fn from(n: L4gOrderByPartsClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gOrderKeyPart {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ORDER_KEY_PART as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ORDER_KEY_PART
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gOrderKeyPart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gOrderKeyPart")
                .field("value", &support::DebugSyntaxResult(self.value()))
                .field(
                    "direction",
                    &support::DebugOptionalElement(self.direction()),
                )
                .finish()
        } else {
            f.debug_struct("L4gOrderKeyPart").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gOrderKeyPart> for SyntaxNode {
    fn from(n: L4gOrderKeyPart) -> Self {
        n.syntax
    }
}
impl From<L4gOrderKeyPart> for SyntaxElement {
    fn from(n: L4gOrderKeyPart) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gOrderWithClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ORDER_WITH_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ORDER_WITH_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gOrderWithClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gOrderWithClause")
                .field(
                    "order_token",
                    &support::DebugSyntaxResult(self.order_token()),
                )
                .field("with_token", &support::DebugSyntaxResult(self.with_token()))
                .field("value", &support::DebugSyntaxResult(self.value()))
                .finish()
        } else {
            f.debug_struct("L4gOrderWithClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gOrderWithClause> for SyntaxNode {
    fn from(n: L4gOrderWithClause) -> Self {
        n.syntax
    }
}
impl From<L4gOrderWithClause> for SyntaxElement {
    fn from(n: L4gOrderWithClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gParameters {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_PARAMETERS as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_PARAMETERS
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gParameters {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gParameters")
                .field(
                    "l_paren_token",
                    &support::DebugSyntaxResult(self.l_paren_token()),
                )
                .field("parameters", &self.parameters())
                .field(
                    "r_paren_token",
                    &support::DebugSyntaxResult(self.r_paren_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gParameters").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gParameters> for SyntaxNode {
    fn from(n: L4gParameters) -> Self {
        n.syntax
    }
}
impl From<L4gParameters> for SyntaxElement {
    fn from(n: L4gParameters) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gParenthesizedExpression {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_PARENTHESIZED_EXPRESSION as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_PARENTHESIZED_EXPRESSION
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gParenthesizedExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gParenthesizedExpression")
                .field(
                    "l_paren_token",
                    &support::DebugSyntaxResult(self.l_paren_token()),
                )
                .field("expression", &support::DebugSyntaxResult(self.expression()))
                .field(
                    "r_paren_token",
                    &support::DebugSyntaxResult(self.r_paren_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gParenthesizedExpression").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gParenthesizedExpression> for SyntaxNode {
    fn from(n: L4gParenthesizedExpression) -> Self {
        n.syntax
    }
}
impl From<L4gParenthesizedExpression> for SyntaxElement {
    fn from(n: L4gParenthesizedExpression) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gQualifiedName {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_QUALIFIED_NAME as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_QUALIFIED_NAME
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gQualifiedName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gQualifiedName")
                .field("parts", &self.parts())
                .finish()
        } else {
            f.debug_struct("L4gQualifiedName").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gQualifiedName> for SyntaxNode {
    fn from(n: L4gQualifiedName) -> Self {
        n.syntax
    }
}
impl From<L4gQualifiedName> for SyntaxElement {
    fn from(n: L4gQualifiedName) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gRangeExpression {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_RANGE_EXPRESSION as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_RANGE_EXPRESSION
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gRangeExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gRangeExpression")
                .field("start", &support::DebugSyntaxResult(self.start()))
                .field("dot2_token", &support::DebugSyntaxResult(self.dot2_token()))
                .field("end", &support::DebugOptionalElement(self.end()))
                .finish()
        } else {
            f.debug_struct("L4gRangeExpression").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gRangeExpression> for SyntaxNode {
    fn from(n: L4gRangeExpression) -> Self {
        n.syntax
    }
}
impl From<L4gRangeExpression> for SyntaxElement {
    fn from(n: L4gRangeExpression) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gReadMode {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_READ_MODE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_READ_MODE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gReadMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gReadMode")
                .field(
                    "value_token",
                    &support::DebugSyntaxResult(self.value_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gReadMode").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gReadMode> for SyntaxNode {
    fn from(n: L4gReadMode) -> Self {
        n.syntax
    }
}
impl From<L4gReadMode> for SyntaxElement {
    fn from(n: L4gReadMode) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gRepeatStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_REPEAT_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_REPEAT_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gRepeatStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gRepeatStatement")
                .field(
                    "repeat_token",
                    &support::DebugSyntaxResult(self.repeat_token()),
                )
                .field("body", &self.body())
                .field(
                    "until_clause",
                    &support::DebugOptionalElement(self.until_clause()),
                )
                .finish()
        } else {
            f.debug_struct("L4gRepeatStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gRepeatStatement> for SyntaxNode {
    fn from(n: L4gRepeatStatement) -> Self {
        n.syntax
    }
}
impl From<L4gRepeatStatement> for SyntaxElement {
    fn from(n: L4gRepeatStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gReturnStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_RETURN_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_RETURN_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gReturnStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gReturnStatement")
                .field(
                    "return_token",
                    &support::DebugSyntaxResult(self.return_token()),
                )
                .field("value", &support::DebugOptionalElement(self.value()))
                .finish()
        } else {
            f.debug_struct("L4gReturnStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gReturnStatement> for SyntaxNode {
    fn from(n: L4gReturnStatement) -> Self {
        n.syntax
    }
}
impl From<L4gReturnStatement> for SyntaxElement {
    fn from(n: L4gReturnStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gRoot {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ROOT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ROOT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gRoot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gRoot")
                .field(
                    "bom_token",
                    &support::DebugOptionalElement(self.bom_token()),
                )
                .field("statements", &self.statements())
                .field("eof_token", &support::DebugSyntaxResult(self.eof_token()))
                .finish()
        } else {
            f.debug_struct("L4gRoot").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gRoot> for SyntaxNode {
    fn from(n: L4gRoot) -> Self {
        n.syntax
    }
}
impl From<L4gRoot> for SyntaxElement {
    fn from(n: L4gRoot) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gSizeClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_SIZE_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_SIZE_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gSizeClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gSizeClause")
                .field(
                    "l_paren_token",
                    &support::DebugSyntaxResult(self.l_paren_token()),
                )
                .field("size", &support::DebugOptionalElement(self.size()))
                .field(
                    "r_paren_token",
                    &support::DebugSyntaxResult(self.r_paren_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gSizeClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gSizeClause> for SyntaxNode {
    fn from(n: L4gSizeClause) -> Self {
        n.syntax
    }
}
impl From<L4gSizeClause> for SyntaxElement {
    fn from(n: L4gSizeClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gSizedClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_SIZED_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_SIZED_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gSizedClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gSizedClause")
                .field(
                    "sized_token",
                    &support::DebugSyntaxResult(self.sized_token()),
                )
                .field("size", &support::DebugSyntaxResult(self.size()))
                .finish()
        } else {
            f.debug_struct("L4gSizedClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gSizedClause> for SyntaxNode {
    fn from(n: L4gSizedClause) -> Self {
        n.syntax
    }
}
impl From<L4gSizedClause> for SyntaxElement {
    fn from(n: L4gSizedClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gSqlClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_SQL_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_SQL_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gSqlClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gSqlClause")
                .field("sql_token", &support::DebugSyntaxResult(self.sql_token()))
                .field("value", &support::DebugSyntaxResult(self.value()))
                .finish()
        } else {
            f.debug_struct("L4gSqlClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gSqlClause> for SyntaxNode {
    fn from(n: L4gSqlClause) -> Self {
        n.syntax
    }
}
impl From<L4gSqlClause> for SyntaxElement {
    fn from(n: L4gSqlClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gStatementSeparator {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_STATEMENT_SEPARATOR as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_STATEMENT_SEPARATOR
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gStatementSeparator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gStatementSeparator")
                .field(
                    "value_token",
                    &support::DebugSyntaxResult(self.value_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gStatementSeparator").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gStatementSeparator> for SyntaxNode {
    fn from(n: L4gStatementSeparator) -> Self {
        n.syntax
    }
}
impl From<L4gStatementSeparator> for SyntaxElement {
    fn from(n: L4gStatementSeparator) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gStepClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_STEP_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_STEP_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gStepClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gStepClause")
                .field("step_token", &support::DebugSyntaxResult(self.step_token()))
                .field("value", &support::DebugSyntaxResult(self.value()))
                .finish()
        } else {
            f.debug_struct("L4gStepClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gStepClause> for SyntaxNode {
    fn from(n: L4gStepClause) -> Self {
        n.syntax
    }
}
impl From<L4gStepClause> for SyntaxElement {
    fn from(n: L4gStepClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gStringLiteralExpression {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_STRING_LITERAL_EXPRESSION as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_STRING_LITERAL_EXPRESSION
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gStringLiteralExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gStringLiteralExpression")
                .field(
                    "value_token",
                    &support::DebugSyntaxResult(self.value_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gStringLiteralExpression").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gStringLiteralExpression> for SyntaxNode {
    fn from(n: L4gStringLiteralExpression) -> Self {
        n.syntax
    }
}
impl From<L4gStringLiteralExpression> for SyntaxElement {
    fn from(n: L4gStringLiteralExpression) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gSubprogStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_SUBPROG_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_SUBPROG_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gSubprogStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gSubprogStatement")
                .field("keyword", &support::DebugSyntaxResult(self.keyword()))
                .field("name", &support::DebugSyntaxResult(self.name()))
                .field(
                    "parameters",
                    &support::DebugOptionalElement(self.parameters()),
                )
                .field("body", &self.body())
                .field("end", &support::DebugOptionalElement(self.end()))
                .finish()
        } else {
            f.debug_struct("L4gSubprogStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gSubprogStatement> for SyntaxNode {
    fn from(n: L4gSubprogStatement) -> Self {
        n.syntax
    }
}
impl From<L4gSubprogStatement> for SyntaxElement {
    fn from(n: L4gSubprogStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gTitledStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_TITLED_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_TITLED_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gTitledStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gTitledStatement")
                .field(
                    "titled_token",
                    &support::DebugSyntaxResult(self.titled_token()),
                )
                .field("mask", &support::DebugSyntaxResult(self.mask()))
                .field("value", &support::DebugSyntaxResult(self.value()))
                .finish()
        } else {
            f.debug_struct("L4gTitledStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gTitledStatement> for SyntaxNode {
    fn from(n: L4gTitledStatement) -> Self {
        n.syntax
    }
}
impl From<L4gTitledStatement> for SyntaxElement {
    fn from(n: L4gTitledStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gToClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_TO_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_TO_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gToClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gToClause")
                .field("to_token", &support::DebugSyntaxResult(self.to_token()))
                .field("value", &support::DebugSyntaxResult(self.value()))
                .finish()
        } else {
            f.debug_struct("L4gToClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gToClause> for SyntaxNode {
    fn from(n: L4gToClause) -> Self {
        n.syntax
    }
}
impl From<L4gToClause> for SyntaxElement {
    fn from(n: L4gToClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gTransactionBlock {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_TRANSACTION_BLOCK as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_TRANSACTION_BLOCK
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gTransactionBlock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gTransactionBlock")
                .field("begin", &support::DebugSyntaxResult(self.begin()))
                .field("body", &self.body())
                .field("end", &support::DebugOptionalElement(self.end()))
                .finish()
        } else {
            f.debug_struct("L4gTransactionBlock").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gTransactionBlock> for SyntaxNode {
    fn from(n: L4gTransactionBlock) -> Self {
        n.syntax
    }
}
impl From<L4gTransactionBlock> for SyntaxElement {
    fn from(n: L4gTransactionBlock) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gType {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_TYPE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_TYPE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gType")
                .field(
                    "value_token",
                    &support::DebugSyntaxResult(self.value_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gType").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gType> for SyntaxNode {
    fn from(n: L4gType) -> Self {
        n.syntax
    }
}
impl From<L4gType> for SyntaxElement {
    fn from(n: L4gType) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gTypedDeclarationStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_TYPED_DECLARATION_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_TYPED_DECLARATION_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gTypedDeclarationStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gTypedDeclarationStatement")
                .field("ty", &support::DebugSyntaxResult(self.ty()))
                .field("declarators", &self.declarators())
                .finish()
        } else {
            f.debug_struct("L4gTypedDeclarationStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gTypedDeclarationStatement> for SyntaxNode {
    fn from(n: L4gTypedDeclarationStatement) -> Self {
        n.syntax
    }
}
impl From<L4gTypedDeclarationStatement> for SyntaxElement {
    fn from(n: L4gTypedDeclarationStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gUnaryExpression {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_UNARY_EXPRESSION as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_UNARY_EXPRESSION
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gUnaryExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gUnaryExpression")
                .field("operator", &support::DebugSyntaxResult(self.operator()))
                .field("argument", &support::DebugSyntaxResult(self.argument()))
                .finish()
        } else {
            f.debug_struct("L4gUnaryExpression").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gUnaryExpression> for SyntaxNode {
    fn from(n: L4gUnaryExpression) -> Self {
        n.syntax
    }
}
impl From<L4gUnaryExpression> for SyntaxElement {
    fn from(n: L4gUnaryExpression) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gUntilClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_UNTIL_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_UNTIL_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gUntilClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gUntilClause")
                .field(
                    "until_token",
                    &support::DebugSyntaxResult(self.until_token()),
                )
                .field("condition", &support::DebugSyntaxResult(self.condition()))
                .finish()
        } else {
            f.debug_struct("L4gUntilClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gUntilClause> for SyntaxNode {
    fn from(n: L4gUntilClause) -> Self {
        n.syntax
    }
}
impl From<L4gUntilClause> for SyntaxElement {
    fn from(n: L4gUntilClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gUsingClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_USING_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_USING_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gUsingClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gUsingClause")
                .field(
                    "using_token",
                    &support::DebugSyntaxResult(self.using_token()),
                )
                .field("operands", &self.operands())
                .finish()
        } else {
            f.debug_struct("L4gUsingClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gUsingClause> for SyntaxNode {
    fn from(n: L4gUsingClause) -> Self {
        n.syntax
    }
}
impl From<L4gUsingClause> for SyntaxElement {
    fn from(n: L4gUsingClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gWhenClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_WHEN_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_WHEN_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gWhenClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gWhenClause")
                .field("when_token", &support::DebugSyntaxResult(self.when_token()))
                .field("values", &self.values())
                .field("body", &self.body())
                .finish()
        } else {
            f.debug_struct("L4gWhenClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gWhenClause> for SyntaxNode {
    fn from(n: L4gWhenClause) -> Self {
        n.syntax
    }
}
impl From<L4gWhenClause> for SyntaxElement {
    fn from(n: L4gWhenClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gWhenDefaultClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_WHEN_DEFAULT_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_WHEN_DEFAULT_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gWhenDefaultClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gWhenDefaultClause")
                .field(
                    "when_token",
                    &support::DebugOptionalElement(self.when_token()),
                )
                .field(
                    "default_token",
                    &support::DebugSyntaxResult(self.default_token()),
                )
                .field("body", &self.body())
                .finish()
        } else {
            f.debug_struct("L4gWhenDefaultClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gWhenDefaultClause> for SyntaxNode {
    fn from(n: L4gWhenDefaultClause) -> Self {
        n.syntax
    }
}
impl From<L4gWhenDefaultClause> for SyntaxElement {
    fn from(n: L4gWhenDefaultClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gWhereClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_WHERE_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_WHERE_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gWhereClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gWhereClause")
                .field(
                    "where_token",
                    &support::DebugSyntaxResult(self.where_token()),
                )
                .field("condition", &support::DebugSyntaxResult(self.condition()))
                .finish()
        } else {
            f.debug_struct("L4gWhereClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gWhereClause> for SyntaxNode {
    fn from(n: L4gWhereClause) -> Self {
        n.syntax
    }
}
impl From<L4gWhereClause> for SyntaxElement {
    fn from(n: L4gWhereClause) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gWhileStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_WHILE_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_WHILE_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gWhileStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gWhileStatement")
                .field(
                    "while_token",
                    &support::DebugSyntaxResult(self.while_token()),
                )
                .field("condition", &support::DebugSyntaxResult(self.condition()))
                .field("body", &self.body())
                .field(
                    "wend_token",
                    &support::DebugOptionalElement(self.wend_token()),
                )
                .finish()
        } else {
            f.debug_struct("L4gWhileStatement").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gWhileStatement> for SyntaxNode {
    fn from(n: L4gWhileStatement) -> Self {
        n.syntax
    }
}
impl From<L4gWhileStatement> for SyntaxElement {
    fn from(n: L4gWhileStatement) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gWithAssignment {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_WITH_ASSIGNMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_WITH_ASSIGNMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gWithAssignment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gWithAssignment")
                .field("target", &support::DebugSyntaxResult(self.target()))
                .field("operator", &support::DebugSyntaxResult(self.operator()))
                .field("value", &support::DebugSyntaxResult(self.value()))
                .finish()
        } else {
            f.debug_struct("L4gWithAssignment").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gWithAssignment> for SyntaxNode {
    fn from(n: L4gWithAssignment) -> Self {
        n.syntax
    }
}
impl From<L4gWithAssignment> for SyntaxElement {
    fn from(n: L4gWithAssignment) -> Self {
        n.syntax.into()
    }
}
impl AstNode for L4gWithClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_WITH_CLAUSE as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_WITH_CLAUSE
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gWithClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        thread_local! { static DEPTH : std :: cell :: Cell < u8 > = const { std :: cell :: Cell :: new (0) } };
        let current_depth = DEPTH.get();
        let result = if current_depth < 16 {
            DEPTH.set(current_depth + 1);
            f.debug_struct("L4gWithClause")
                .field("with_token", &support::DebugSyntaxResult(self.with_token()))
                .field("operands", &self.operands())
                .finish()
        } else {
            f.debug_struct("L4gWithClause").finish()
        };
        DEPTH.set(current_depth);
        result
    }
}
impl From<L4gWithClause> for SyntaxNode {
    fn from(n: L4gWithClause) -> Self {
        n.syntax
    }
}
impl From<L4gWithClause> for SyntaxElement {
    fn from(n: L4gWithClause) -> Self {
        n.syntax.into()
    }
}
impl From<L4gDynamicCallTarget> for AnyL4gCallTarget {
    fn from(node: L4gDynamicCallTarget) -> Self {
        Self::L4gDynamicCallTarget(node)
    }
}
impl From<L4gNameReference> for AnyL4gCallTarget {
    fn from(node: L4gNameReference) -> Self {
        Self::L4gNameReference(node)
    }
}
impl AstNode for AnyL4gCallTarget {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        L4gDynamicCallTarget::KIND_SET.union(L4gNameReference::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        matches!(kind, L4G_DYNAMIC_CALL_TARGET | L4G_NAME_REFERENCE)
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_DYNAMIC_CALL_TARGET => Self::L4gDynamicCallTarget(L4gDynamicCallTarget { syntax }),
            L4G_NAME_REFERENCE => Self::L4gNameReference(L4gNameReference { syntax }),
            _ => return None,
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gDynamicCallTarget(it) => it.syntax(),
            Self::L4gNameReference(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gDynamicCallTarget(it) => it.into_syntax(),
            Self::L4gNameReference(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gCallTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::L4gDynamicCallTarget(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gNameReference(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gCallTarget> for SyntaxNode {
    fn from(n: AnyL4gCallTarget) -> Self {
        match n {
            AnyL4gCallTarget::L4gDynamicCallTarget(it) => it.into_syntax(),
            AnyL4gCallTarget::L4gNameReference(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gCallTarget> for SyntaxElement {
    fn from(n: AnyL4gCallTarget) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gWhenClause> for AnyL4gCaseClause {
    fn from(node: L4gWhenClause) -> Self {
        Self::L4gWhenClause(node)
    }
}
impl From<L4gWhenDefaultClause> for AnyL4gCaseClause {
    fn from(node: L4gWhenDefaultClause) -> Self {
        Self::L4gWhenDefaultClause(node)
    }
}
impl AstNode for AnyL4gCaseClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        L4gWhenClause::KIND_SET.union(L4gWhenDefaultClause::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        matches!(kind, L4G_WHEN_CLAUSE | L4G_WHEN_DEFAULT_CLAUSE)
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_WHEN_CLAUSE => Self::L4gWhenClause(L4gWhenClause { syntax }),
            L4G_WHEN_DEFAULT_CLAUSE => Self::L4gWhenDefaultClause(L4gWhenDefaultClause { syntax }),
            _ => return None,
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gWhenClause(it) => it.syntax(),
            Self::L4gWhenDefaultClause(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gWhenClause(it) => it.into_syntax(),
            Self::L4gWhenDefaultClause(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gCaseClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::L4gWhenClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gWhenDefaultClause(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gCaseClause> for SyntaxNode {
    fn from(n: AnyL4gCaseClause) -> Self {
        match n {
            AnyL4gCaseClause::L4gWhenClause(it) => it.into_syntax(),
            AnyL4gCaseClause::L4gWhenDefaultClause(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gCaseClause> for SyntaxElement {
    fn from(n: AnyL4gCaseClause) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gAsClause> for AnyL4gClause {
    fn from(node: L4gAsClause) -> Self {
        Self::L4gAsClause(node)
    }
}
impl From<L4gDatabaseKey> for AnyL4gClause {
    fn from(node: L4gDatabaseKey) -> Self {
        Self::L4gDatabaseKey(node)
    }
}
impl From<L4gFromClause> for AnyL4gClause {
    fn from(node: L4gFromClause) -> Self {
        Self::L4gFromClause(node)
    }
}
impl From<L4gOrderByClause> for AnyL4gClause {
    fn from(node: L4gOrderByClause) -> Self {
        Self::L4gOrderByClause(node)
    }
}
impl From<L4gOrderByKeyClause> for AnyL4gClause {
    fn from(node: L4gOrderByKeyClause) -> Self {
        Self::L4gOrderByKeyClause(node)
    }
}
impl From<L4gOrderByPartsClause> for AnyL4gClause {
    fn from(node: L4gOrderByPartsClause) -> Self {
        Self::L4gOrderByPartsClause(node)
    }
}
impl From<L4gOrderWithClause> for AnyL4gClause {
    fn from(node: L4gOrderWithClause) -> Self {
        Self::L4gOrderWithClause(node)
    }
}
impl From<L4gSqlClause> for AnyL4gClause {
    fn from(node: L4gSqlClause) -> Self {
        Self::L4gSqlClause(node)
    }
}
impl From<L4gStepClause> for AnyL4gClause {
    fn from(node: L4gStepClause) -> Self {
        Self::L4gStepClause(node)
    }
}
impl From<L4gToClause> for AnyL4gClause {
    fn from(node: L4gToClause) -> Self {
        Self::L4gToClause(node)
    }
}
impl From<L4gUsingClause> for AnyL4gClause {
    fn from(node: L4gUsingClause) -> Self {
        Self::L4gUsingClause(node)
    }
}
impl From<L4gWhereClause> for AnyL4gClause {
    fn from(node: L4gWhereClause) -> Self {
        Self::L4gWhereClause(node)
    }
}
impl From<L4gWithClause> for AnyL4gClause {
    fn from(node: L4gWithClause) -> Self {
        Self::L4gWithClause(node)
    }
}
impl AstNode for AnyL4gClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> = L4gAsClause::KIND_SET
        .union(L4gDatabaseKey::KIND_SET)
        .union(L4gFromClause::KIND_SET)
        .union(L4gOrderByClause::KIND_SET)
        .union(L4gOrderByKeyClause::KIND_SET)
        .union(L4gOrderByPartsClause::KIND_SET)
        .union(L4gOrderWithClause::KIND_SET)
        .union(L4gSqlClause::KIND_SET)
        .union(L4gStepClause::KIND_SET)
        .union(L4gToClause::KIND_SET)
        .union(L4gUsingClause::KIND_SET)
        .union(L4gWhereClause::KIND_SET)
        .union(L4gWithClause::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        matches!(
            kind,
            L4G_AS_CLAUSE
                | L4G_DATABASE_KEY
                | L4G_FROM_CLAUSE
                | L4G_ORDER_BY_CLAUSE
                | L4G_ORDER_BY_KEY_CLAUSE
                | L4G_ORDER_BY_PARTS_CLAUSE
                | L4G_ORDER_WITH_CLAUSE
                | L4G_SQL_CLAUSE
                | L4G_STEP_CLAUSE
                | L4G_TO_CLAUSE
                | L4G_USING_CLAUSE
                | L4G_WHERE_CLAUSE
                | L4G_WITH_CLAUSE
        )
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_AS_CLAUSE => Self::L4gAsClause(L4gAsClause { syntax }),
            L4G_DATABASE_KEY => Self::L4gDatabaseKey(L4gDatabaseKey { syntax }),
            L4G_FROM_CLAUSE => Self::L4gFromClause(L4gFromClause { syntax }),
            L4G_ORDER_BY_CLAUSE => Self::L4gOrderByClause(L4gOrderByClause { syntax }),
            L4G_ORDER_BY_KEY_CLAUSE => Self::L4gOrderByKeyClause(L4gOrderByKeyClause { syntax }),
            L4G_ORDER_BY_PARTS_CLAUSE => {
                Self::L4gOrderByPartsClause(L4gOrderByPartsClause { syntax })
            }
            L4G_ORDER_WITH_CLAUSE => Self::L4gOrderWithClause(L4gOrderWithClause { syntax }),
            L4G_SQL_CLAUSE => Self::L4gSqlClause(L4gSqlClause { syntax }),
            L4G_STEP_CLAUSE => Self::L4gStepClause(L4gStepClause { syntax }),
            L4G_TO_CLAUSE => Self::L4gToClause(L4gToClause { syntax }),
            L4G_USING_CLAUSE => Self::L4gUsingClause(L4gUsingClause { syntax }),
            L4G_WHERE_CLAUSE => Self::L4gWhereClause(L4gWhereClause { syntax }),
            L4G_WITH_CLAUSE => Self::L4gWithClause(L4gWithClause { syntax }),
            _ => return None,
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gAsClause(it) => it.syntax(),
            Self::L4gDatabaseKey(it) => it.syntax(),
            Self::L4gFromClause(it) => it.syntax(),
            Self::L4gOrderByClause(it) => it.syntax(),
            Self::L4gOrderByKeyClause(it) => it.syntax(),
            Self::L4gOrderByPartsClause(it) => it.syntax(),
            Self::L4gOrderWithClause(it) => it.syntax(),
            Self::L4gSqlClause(it) => it.syntax(),
            Self::L4gStepClause(it) => it.syntax(),
            Self::L4gToClause(it) => it.syntax(),
            Self::L4gUsingClause(it) => it.syntax(),
            Self::L4gWhereClause(it) => it.syntax(),
            Self::L4gWithClause(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gAsClause(it) => it.into_syntax(),
            Self::L4gDatabaseKey(it) => it.into_syntax(),
            Self::L4gFromClause(it) => it.into_syntax(),
            Self::L4gOrderByClause(it) => it.into_syntax(),
            Self::L4gOrderByKeyClause(it) => it.into_syntax(),
            Self::L4gOrderByPartsClause(it) => it.into_syntax(),
            Self::L4gOrderWithClause(it) => it.into_syntax(),
            Self::L4gSqlClause(it) => it.into_syntax(),
            Self::L4gStepClause(it) => it.into_syntax(),
            Self::L4gToClause(it) => it.into_syntax(),
            Self::L4gUsingClause(it) => it.into_syntax(),
            Self::L4gWhereClause(it) => it.into_syntax(),
            Self::L4gWithClause(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::L4gAsClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gDatabaseKey(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gFromClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gOrderByClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gOrderByKeyClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gOrderByPartsClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gOrderWithClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gSqlClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gStepClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gToClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gUsingClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gWhereClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gWithClause(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gClause> for SyntaxNode {
    fn from(n: AnyL4gClause) -> Self {
        match n {
            AnyL4gClause::L4gAsClause(it) => it.into_syntax(),
            AnyL4gClause::L4gDatabaseKey(it) => it.into_syntax(),
            AnyL4gClause::L4gFromClause(it) => it.into_syntax(),
            AnyL4gClause::L4gOrderByClause(it) => it.into_syntax(),
            AnyL4gClause::L4gOrderByKeyClause(it) => it.into_syntax(),
            AnyL4gClause::L4gOrderByPartsClause(it) => it.into_syntax(),
            AnyL4gClause::L4gOrderWithClause(it) => it.into_syntax(),
            AnyL4gClause::L4gSqlClause(it) => it.into_syntax(),
            AnyL4gClause::L4gStepClause(it) => it.into_syntax(),
            AnyL4gClause::L4gToClause(it) => it.into_syntax(),
            AnyL4gClause::L4gUsingClause(it) => it.into_syntax(),
            AnyL4gClause::L4gWhereClause(it) => it.into_syntax(),
            AnyL4gClause::L4gWithClause(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gClause> for SyntaxElement {
    fn from(n: AnyL4gClause) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gCommandClause> for AnyL4gCommandArgument {
    fn from(node: L4gCommandClause) -> Self {
        Self::L4gCommandClause(node)
    }
}
impl From<L4gCommandPunctuation> for AnyL4gCommandArgument {
    fn from(node: L4gCommandPunctuation) -> Self {
        Self::L4gCommandPunctuation(node)
    }
}
impl AstNode for AnyL4gCommandArgument {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> = AnyL4gExpression::KIND_SET
        .union(L4gCommandClause::KIND_SET)
        .union(L4gCommandPunctuation::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        match kind {
            L4G_COMMAND_CLAUSE | L4G_COMMAND_PUNCTUATION => true,
            k if AnyL4gExpression::can_cast(k) => true,
            _ => false,
        }
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_COMMAND_CLAUSE => Self::L4gCommandClause(L4gCommandClause { syntax }),
            L4G_COMMAND_PUNCTUATION => {
                Self::L4gCommandPunctuation(L4gCommandPunctuation { syntax })
            }
            _ => {
                if let Some(any_l4g_expression) = AnyL4gExpression::cast(syntax) {
                    return Some(Self::AnyL4gExpression(any_l4g_expression));
                }
                return None;
            }
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gCommandClause(it) => it.syntax(),
            Self::L4gCommandPunctuation(it) => it.syntax(),
            Self::AnyL4gExpression(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gCommandClause(it) => it.into_syntax(),
            Self::L4gCommandPunctuation(it) => it.into_syntax(),
            Self::AnyL4gExpression(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gCommandArgument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AnyL4gExpression(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gCommandClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gCommandPunctuation(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gCommandArgument> for SyntaxNode {
    fn from(n: AnyL4gCommandArgument) -> Self {
        match n {
            AnyL4gCommandArgument::AnyL4gExpression(it) => it.into_syntax(),
            AnyL4gCommandArgument::L4gCommandClause(it) => it.into_syntax(),
            AnyL4gCommandArgument::L4gCommandPunctuation(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gCommandArgument> for SyntaxElement {
    fn from(n: AnyL4gCommandArgument) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gAsAliasClause> for AnyL4gControlClause {
    fn from(node: L4gAsAliasClause) -> Self {
        Self::L4gAsAliasClause(node)
    }
}
impl From<L4gControlBoxClause> for AnyL4gControlClause {
    fn from(node: L4gControlBoxClause) -> Self {
        Self::L4gControlBoxClause(node)
    }
}
impl From<L4gControlFolderClause> for AnyL4gControlClause {
    fn from(node: L4gControlFolderClause) -> Self {
        Self::L4gControlFolderClause(node)
    }
}
impl From<L4gControlMaskClause> for AnyL4gControlClause {
    fn from(node: L4gControlMaskClause) -> Self {
        Self::L4gControlMaskClause(node)
    }
}
impl From<L4gControlWithClause> for AnyL4gControlClause {
    fn from(node: L4gControlWithClause) -> Self {
        Self::L4gControlWithClause(node)
    }
}
impl From<L4gControlWordClause> for AnyL4gControlClause {
    fn from(node: L4gControlWordClause) -> Self {
        Self::L4gControlWordClause(node)
    }
}
impl From<L4gFromClause> for AnyL4gControlClause {
    fn from(node: L4gFromClause) -> Self {
        Self::L4gFromClause(node)
    }
}
impl AstNode for AnyL4gControlClause {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> = L4gAsAliasClause::KIND_SET
        .union(L4gControlBoxClause::KIND_SET)
        .union(L4gControlFolderClause::KIND_SET)
        .union(L4gControlMaskClause::KIND_SET)
        .union(L4gControlWithClause::KIND_SET)
        .union(L4gControlWordClause::KIND_SET)
        .union(L4gFromClause::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        matches!(
            kind,
            L4G_AS_ALIAS_CLAUSE
                | L4G_CONTROL_BOX_CLAUSE
                | L4G_CONTROL_FOLDER_CLAUSE
                | L4G_CONTROL_MASK_CLAUSE
                | L4G_CONTROL_WITH_CLAUSE
                | L4G_CONTROL_WORD_CLAUSE
                | L4G_FROM_CLAUSE
        )
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_AS_ALIAS_CLAUSE => Self::L4gAsAliasClause(L4gAsAliasClause { syntax }),
            L4G_CONTROL_BOX_CLAUSE => Self::L4gControlBoxClause(L4gControlBoxClause { syntax }),
            L4G_CONTROL_FOLDER_CLAUSE => {
                Self::L4gControlFolderClause(L4gControlFolderClause { syntax })
            }
            L4G_CONTROL_MASK_CLAUSE => Self::L4gControlMaskClause(L4gControlMaskClause { syntax }),
            L4G_CONTROL_WITH_CLAUSE => Self::L4gControlWithClause(L4gControlWithClause { syntax }),
            L4G_CONTROL_WORD_CLAUSE => Self::L4gControlWordClause(L4gControlWordClause { syntax }),
            L4G_FROM_CLAUSE => Self::L4gFromClause(L4gFromClause { syntax }),
            _ => return None,
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gAsAliasClause(it) => it.syntax(),
            Self::L4gControlBoxClause(it) => it.syntax(),
            Self::L4gControlFolderClause(it) => it.syntax(),
            Self::L4gControlMaskClause(it) => it.syntax(),
            Self::L4gControlWithClause(it) => it.syntax(),
            Self::L4gControlWordClause(it) => it.syntax(),
            Self::L4gFromClause(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gAsAliasClause(it) => it.into_syntax(),
            Self::L4gControlBoxClause(it) => it.into_syntax(),
            Self::L4gControlFolderClause(it) => it.into_syntax(),
            Self::L4gControlMaskClause(it) => it.into_syntax(),
            Self::L4gControlWithClause(it) => it.into_syntax(),
            Self::L4gControlWordClause(it) => it.into_syntax(),
            Self::L4gFromClause(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gControlClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::L4gAsAliasClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gControlBoxClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gControlFolderClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gControlMaskClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gControlWithClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gControlWordClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gFromClause(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gControlClause> for SyntaxNode {
    fn from(n: AnyL4gControlClause) -> Self {
        match n {
            AnyL4gControlClause::L4gAsAliasClause(it) => it.into_syntax(),
            AnyL4gControlClause::L4gControlBoxClause(it) => it.into_syntax(),
            AnyL4gControlClause::L4gControlFolderClause(it) => it.into_syntax(),
            AnyL4gControlClause::L4gControlMaskClause(it) => it.into_syntax(),
            AnyL4gControlClause::L4gControlWithClause(it) => it.into_syntax(),
            AnyL4gControlClause::L4gControlWordClause(it) => it.into_syntax(),
            AnyL4gControlClause::L4gFromClause(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gControlClause> for SyntaxElement {
    fn from(n: AnyL4gControlClause) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gBogusDeclarator> for AnyL4gDeclarator {
    fn from(node: L4gBogusDeclarator) -> Self {
        Self::L4gBogusDeclarator(node)
    }
}
impl From<L4gDeclarator> for AnyL4gDeclarator {
    fn from(node: L4gDeclarator) -> Self {
        Self::L4gDeclarator(node)
    }
}
impl AstNode for AnyL4gDeclarator {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        L4gBogusDeclarator::KIND_SET.union(L4gDeclarator::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        matches!(kind, L4G_BOGUS_DECLARATOR | L4G_DECLARATOR)
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_BOGUS_DECLARATOR => Self::L4gBogusDeclarator(L4gBogusDeclarator { syntax }),
            L4G_DECLARATOR => Self::L4gDeclarator(L4gDeclarator { syntax }),
            _ => return None,
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gBogusDeclarator(it) => it.syntax(),
            Self::L4gDeclarator(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gBogusDeclarator(it) => it.into_syntax(),
            Self::L4gDeclarator(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gDeclarator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::L4gBogusDeclarator(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gDeclarator(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gDeclarator> for SyntaxNode {
    fn from(n: AnyL4gDeclarator) -> Self {
        match n {
            AnyL4gDeclarator::L4gBogusDeclarator(it) => it.into_syntax(),
            AnyL4gDeclarator::L4gDeclarator(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gDeclarator> for SyntaxElement {
    fn from(n: AnyL4gDeclarator) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gDynamicUsingClause> for AnyL4gDeclaratorUsing {
    fn from(node: L4gDynamicUsingClause) -> Self {
        Self::L4gDynamicUsingClause(node)
    }
}
impl From<L4gUsingClause> for AnyL4gDeclaratorUsing {
    fn from(node: L4gUsingClause) -> Self {
        Self::L4gUsingClause(node)
    }
}
impl AstNode for AnyL4gDeclaratorUsing {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        L4gDynamicUsingClause::KIND_SET.union(L4gUsingClause::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        matches!(kind, L4G_DYNAMIC_USING_CLAUSE | L4G_USING_CLAUSE)
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_DYNAMIC_USING_CLAUSE => {
                Self::L4gDynamicUsingClause(L4gDynamicUsingClause { syntax })
            }
            L4G_USING_CLAUSE => Self::L4gUsingClause(L4gUsingClause { syntax }),
            _ => return None,
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gDynamicUsingClause(it) => it.syntax(),
            Self::L4gUsingClause(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gDynamicUsingClause(it) => it.into_syntax(),
            Self::L4gUsingClause(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gDeclaratorUsing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::L4gDynamicUsingClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gUsingClause(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gDeclaratorUsing> for SyntaxNode {
    fn from(n: AnyL4gDeclaratorUsing) -> Self {
        match n {
            AnyL4gDeclaratorUsing::L4gDynamicUsingClause(it) => it.into_syntax(),
            AnyL4gDeclaratorUsing::L4gUsingClause(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gDeclaratorUsing> for SyntaxElement {
    fn from(n: AnyL4gDeclaratorUsing) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gOmittedBound> for AnyL4gDimensionBound {
    fn from(node: L4gOmittedBound) -> Self {
        Self::L4gOmittedBound(node)
    }
}
impl AstNode for AnyL4gDimensionBound {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        AnyL4gExpression::KIND_SET.union(L4gOmittedBound::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        match kind {
            L4G_OMITTED_BOUND => true,
            k if AnyL4gExpression::can_cast(k) => true,
            _ => false,
        }
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_OMITTED_BOUND => Self::L4gOmittedBound(L4gOmittedBound { syntax }),
            _ => {
                if let Some(any_l4g_expression) = AnyL4gExpression::cast(syntax) {
                    return Some(Self::AnyL4gExpression(any_l4g_expression));
                }
                return None;
            }
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gOmittedBound(it) => it.syntax(),
            Self::AnyL4gExpression(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gOmittedBound(it) => it.into_syntax(),
            Self::AnyL4gExpression(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gDimensionBound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AnyL4gExpression(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gOmittedBound(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gDimensionBound> for SyntaxNode {
    fn from(n: AnyL4gDimensionBound) -> Self {
        match n {
            AnyL4gDimensionBound::AnyL4gExpression(it) => it.into_syntax(),
            AnyL4gDimensionBound::L4gOmittedBound(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gDimensionBound> for SyntaxElement {
    fn from(n: AnyL4gDimensionBound) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gBinaryExpression> for AnyL4gExpression {
    fn from(node: L4gBinaryExpression) -> Self {
        Self::L4gBinaryExpression(node)
    }
}
impl From<L4gBogusExpression> for AnyL4gExpression {
    fn from(node: L4gBogusExpression) -> Self {
        Self::L4gBogusExpression(node)
    }
}
impl From<L4gCallExpression> for AnyL4gExpression {
    fn from(node: L4gCallExpression) -> Self {
        Self::L4gCallExpression(node)
    }
}
impl From<L4gClassReference> for AnyL4gExpression {
    fn from(node: L4gClassReference) -> Self {
        Self::L4gClassReference(node)
    }
}
impl From<L4gDateLiteralExpression> for AnyL4gExpression {
    fn from(node: L4gDateLiteralExpression) -> Self {
        Self::L4gDateLiteralExpression(node)
    }
}
impl From<L4gDynamicFuncExpression> for AnyL4gExpression {
    fn from(node: L4gDynamicFuncExpression) -> Self {
        Self::L4gDynamicFuncExpression(node)
    }
}
impl From<L4gFieldReference> for AnyL4gExpression {
    fn from(node: L4gFieldReference) -> Self {
        Self::L4gFieldReference(node)
    }
}
impl From<L4gFuncExpression> for AnyL4gExpression {
    fn from(node: L4gFuncExpression) -> Self {
        Self::L4gFuncExpression(node)
    }
}
impl From<L4gJavaBridgeCallExpression> for AnyL4gExpression {
    fn from(node: L4gJavaBridgeCallExpression) -> Self {
        Self::L4gJavaBridgeCallExpression(node)
    }
}
impl From<L4gKeyValueExpression> for AnyL4gExpression {
    fn from(node: L4gKeyValueExpression) -> Self {
        Self::L4gKeyValueExpression(node)
    }
}
impl From<L4gLabelReference> for AnyL4gExpression {
    fn from(node: L4gLabelReference) -> Self {
        Self::L4gLabelReference(node)
    }
}
impl From<L4gMemberExpression> for AnyL4gExpression {
    fn from(node: L4gMemberExpression) -> Self {
        Self::L4gMemberExpression(node)
    }
}
impl From<L4gNameReference> for AnyL4gExpression {
    fn from(node: L4gNameReference) -> Self {
        Self::L4gNameReference(node)
    }
}
impl From<L4gNewInstanceExpression> for AnyL4gExpression {
    fn from(node: L4gNewInstanceExpression) -> Self {
        Self::L4gNewInstanceExpression(node)
    }
}
impl From<L4gNumberLiteralExpression> for AnyL4gExpression {
    fn from(node: L4gNumberLiteralExpression) -> Self {
        Self::L4gNumberLiteralExpression(node)
    }
}
impl From<L4gParenthesizedExpression> for AnyL4gExpression {
    fn from(node: L4gParenthesizedExpression) -> Self {
        Self::L4gParenthesizedExpression(node)
    }
}
impl From<L4gRangeExpression> for AnyL4gExpression {
    fn from(node: L4gRangeExpression) -> Self {
        Self::L4gRangeExpression(node)
    }
}
impl From<L4gStringLiteralExpression> for AnyL4gExpression {
    fn from(node: L4gStringLiteralExpression) -> Self {
        Self::L4gStringLiteralExpression(node)
    }
}
impl From<L4gUnaryExpression> for AnyL4gExpression {
    fn from(node: L4gUnaryExpression) -> Self {
        Self::L4gUnaryExpression(node)
    }
}
impl AstNode for AnyL4gExpression {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> = L4gBinaryExpression::KIND_SET
        .union(L4gBogusExpression::KIND_SET)
        .union(L4gCallExpression::KIND_SET)
        .union(L4gClassReference::KIND_SET)
        .union(L4gDateLiteralExpression::KIND_SET)
        .union(L4gDynamicFuncExpression::KIND_SET)
        .union(L4gFieldReference::KIND_SET)
        .union(L4gFuncExpression::KIND_SET)
        .union(L4gJavaBridgeCallExpression::KIND_SET)
        .union(L4gKeyValueExpression::KIND_SET)
        .union(L4gLabelReference::KIND_SET)
        .union(L4gMemberExpression::KIND_SET)
        .union(L4gNameReference::KIND_SET)
        .union(L4gNewInstanceExpression::KIND_SET)
        .union(L4gNumberLiteralExpression::KIND_SET)
        .union(L4gParenthesizedExpression::KIND_SET)
        .union(L4gRangeExpression::KIND_SET)
        .union(L4gStringLiteralExpression::KIND_SET)
        .union(L4gUnaryExpression::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        matches!(
            kind,
            L4G_BINARY_EXPRESSION
                | L4G_BOGUS_EXPRESSION
                | L4G_CALL_EXPRESSION
                | L4G_CLASS_REFERENCE
                | L4G_DATE_LITERAL_EXPRESSION
                | L4G_DYNAMIC_FUNC_EXPRESSION
                | L4G_FIELD_REFERENCE
                | L4G_FUNC_EXPRESSION
                | L4G_JAVA_BRIDGE_CALL_EXPRESSION
                | L4G_KEY_VALUE_EXPRESSION
                | L4G_LABEL_REFERENCE
                | L4G_MEMBER_EXPRESSION
                | L4G_NAME_REFERENCE
                | L4G_NEW_INSTANCE_EXPRESSION
                | L4G_NUMBER_LITERAL_EXPRESSION
                | L4G_PARENTHESIZED_EXPRESSION
                | L4G_RANGE_EXPRESSION
                | L4G_STRING_LITERAL_EXPRESSION
                | L4G_UNARY_EXPRESSION
        )
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_BINARY_EXPRESSION => Self::L4gBinaryExpression(L4gBinaryExpression { syntax }),
            L4G_BOGUS_EXPRESSION => Self::L4gBogusExpression(L4gBogusExpression { syntax }),
            L4G_CALL_EXPRESSION => Self::L4gCallExpression(L4gCallExpression { syntax }),
            L4G_CLASS_REFERENCE => Self::L4gClassReference(L4gClassReference { syntax }),
            L4G_DATE_LITERAL_EXPRESSION => {
                Self::L4gDateLiteralExpression(L4gDateLiteralExpression { syntax })
            }
            L4G_DYNAMIC_FUNC_EXPRESSION => {
                Self::L4gDynamicFuncExpression(L4gDynamicFuncExpression { syntax })
            }
            L4G_FIELD_REFERENCE => Self::L4gFieldReference(L4gFieldReference { syntax }),
            L4G_FUNC_EXPRESSION => Self::L4gFuncExpression(L4gFuncExpression { syntax }),
            L4G_JAVA_BRIDGE_CALL_EXPRESSION => {
                Self::L4gJavaBridgeCallExpression(L4gJavaBridgeCallExpression { syntax })
            }
            L4G_KEY_VALUE_EXPRESSION => {
                Self::L4gKeyValueExpression(L4gKeyValueExpression { syntax })
            }
            L4G_LABEL_REFERENCE => Self::L4gLabelReference(L4gLabelReference { syntax }),
            L4G_MEMBER_EXPRESSION => Self::L4gMemberExpression(L4gMemberExpression { syntax }),
            L4G_NAME_REFERENCE => Self::L4gNameReference(L4gNameReference { syntax }),
            L4G_NEW_INSTANCE_EXPRESSION => {
                Self::L4gNewInstanceExpression(L4gNewInstanceExpression { syntax })
            }
            L4G_NUMBER_LITERAL_EXPRESSION => {
                Self::L4gNumberLiteralExpression(L4gNumberLiteralExpression { syntax })
            }
            L4G_PARENTHESIZED_EXPRESSION => {
                Self::L4gParenthesizedExpression(L4gParenthesizedExpression { syntax })
            }
            L4G_RANGE_EXPRESSION => Self::L4gRangeExpression(L4gRangeExpression { syntax }),
            L4G_STRING_LITERAL_EXPRESSION => {
                Self::L4gStringLiteralExpression(L4gStringLiteralExpression { syntax })
            }
            L4G_UNARY_EXPRESSION => Self::L4gUnaryExpression(L4gUnaryExpression { syntax }),
            _ => return None,
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gBinaryExpression(it) => it.syntax(),
            Self::L4gBogusExpression(it) => it.syntax(),
            Self::L4gCallExpression(it) => it.syntax(),
            Self::L4gClassReference(it) => it.syntax(),
            Self::L4gDateLiteralExpression(it) => it.syntax(),
            Self::L4gDynamicFuncExpression(it) => it.syntax(),
            Self::L4gFieldReference(it) => it.syntax(),
            Self::L4gFuncExpression(it) => it.syntax(),
            Self::L4gJavaBridgeCallExpression(it) => it.syntax(),
            Self::L4gKeyValueExpression(it) => it.syntax(),
            Self::L4gLabelReference(it) => it.syntax(),
            Self::L4gMemberExpression(it) => it.syntax(),
            Self::L4gNameReference(it) => it.syntax(),
            Self::L4gNewInstanceExpression(it) => it.syntax(),
            Self::L4gNumberLiteralExpression(it) => it.syntax(),
            Self::L4gParenthesizedExpression(it) => it.syntax(),
            Self::L4gRangeExpression(it) => it.syntax(),
            Self::L4gStringLiteralExpression(it) => it.syntax(),
            Self::L4gUnaryExpression(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gBinaryExpression(it) => it.into_syntax(),
            Self::L4gBogusExpression(it) => it.into_syntax(),
            Self::L4gCallExpression(it) => it.into_syntax(),
            Self::L4gClassReference(it) => it.into_syntax(),
            Self::L4gDateLiteralExpression(it) => it.into_syntax(),
            Self::L4gDynamicFuncExpression(it) => it.into_syntax(),
            Self::L4gFieldReference(it) => it.into_syntax(),
            Self::L4gFuncExpression(it) => it.into_syntax(),
            Self::L4gJavaBridgeCallExpression(it) => it.into_syntax(),
            Self::L4gKeyValueExpression(it) => it.into_syntax(),
            Self::L4gLabelReference(it) => it.into_syntax(),
            Self::L4gMemberExpression(it) => it.into_syntax(),
            Self::L4gNameReference(it) => it.into_syntax(),
            Self::L4gNewInstanceExpression(it) => it.into_syntax(),
            Self::L4gNumberLiteralExpression(it) => it.into_syntax(),
            Self::L4gParenthesizedExpression(it) => it.into_syntax(),
            Self::L4gRangeExpression(it) => it.into_syntax(),
            Self::L4gStringLiteralExpression(it) => it.into_syntax(),
            Self::L4gUnaryExpression(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::L4gBinaryExpression(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gBogusExpression(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gCallExpression(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gClassReference(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gDateLiteralExpression(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gDynamicFuncExpression(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gFieldReference(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gFuncExpression(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gJavaBridgeCallExpression(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gKeyValueExpression(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gLabelReference(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gMemberExpression(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gNameReference(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gNewInstanceExpression(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gNumberLiteralExpression(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gParenthesizedExpression(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gRangeExpression(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gStringLiteralExpression(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gUnaryExpression(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gExpression> for SyntaxNode {
    fn from(n: AnyL4gExpression) -> Self {
        match n {
            AnyL4gExpression::L4gBinaryExpression(it) => it.into_syntax(),
            AnyL4gExpression::L4gBogusExpression(it) => it.into_syntax(),
            AnyL4gExpression::L4gCallExpression(it) => it.into_syntax(),
            AnyL4gExpression::L4gClassReference(it) => it.into_syntax(),
            AnyL4gExpression::L4gDateLiteralExpression(it) => it.into_syntax(),
            AnyL4gExpression::L4gDynamicFuncExpression(it) => it.into_syntax(),
            AnyL4gExpression::L4gFieldReference(it) => it.into_syntax(),
            AnyL4gExpression::L4gFuncExpression(it) => it.into_syntax(),
            AnyL4gExpression::L4gJavaBridgeCallExpression(it) => it.into_syntax(),
            AnyL4gExpression::L4gKeyValueExpression(it) => it.into_syntax(),
            AnyL4gExpression::L4gLabelReference(it) => it.into_syntax(),
            AnyL4gExpression::L4gMemberExpression(it) => it.into_syntax(),
            AnyL4gExpression::L4gNameReference(it) => it.into_syntax(),
            AnyL4gExpression::L4gNewInstanceExpression(it) => it.into_syntax(),
            AnyL4gExpression::L4gNumberLiteralExpression(it) => it.into_syntax(),
            AnyL4gExpression::L4gParenthesizedExpression(it) => it.into_syntax(),
            AnyL4gExpression::L4gRangeExpression(it) => it.into_syntax(),
            AnyL4gExpression::L4gStringLiteralExpression(it) => it.into_syntax(),
            AnyL4gExpression::L4gUnaryExpression(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gExpression> for SyntaxElement {
    fn from(n: AnyL4gExpression) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gBogusFileColumn> for AnyL4gFileColumn {
    fn from(node: L4gBogusFileColumn) -> Self {
        Self::L4gBogusFileColumn(node)
    }
}
impl From<L4gFileColumn> for AnyL4gFileColumn {
    fn from(node: L4gFileColumn) -> Self {
        Self::L4gFileColumn(node)
    }
}
impl From<L4gFileNameColumn> for AnyL4gFileColumn {
    fn from(node: L4gFileNameColumn) -> Self {
        Self::L4gFileNameColumn(node)
    }
}
impl AstNode for AnyL4gFileColumn {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> = L4gBogusFileColumn::KIND_SET
        .union(L4gFileColumn::KIND_SET)
        .union(L4gFileNameColumn::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        matches!(
            kind,
            L4G_BOGUS_FILE_COLUMN | L4G_FILE_COLUMN | L4G_FILE_NAME_COLUMN
        )
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_BOGUS_FILE_COLUMN => Self::L4gBogusFileColumn(L4gBogusFileColumn { syntax }),
            L4G_FILE_COLUMN => Self::L4gFileColumn(L4gFileColumn { syntax }),
            L4G_FILE_NAME_COLUMN => Self::L4gFileNameColumn(L4gFileNameColumn { syntax }),
            _ => return None,
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gBogusFileColumn(it) => it.syntax(),
            Self::L4gFileColumn(it) => it.syntax(),
            Self::L4gFileNameColumn(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gBogusFileColumn(it) => it.into_syntax(),
            Self::L4gFileColumn(it) => it.into_syntax(),
            Self::L4gFileNameColumn(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gFileColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::L4gBogusFileColumn(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gFileColumn(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gFileNameColumn(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gFileColumn> for SyntaxNode {
    fn from(n: AnyL4gFileColumn) -> Self {
        match n {
            AnyL4gFileColumn::L4gBogusFileColumn(it) => it.into_syntax(),
            AnyL4gFileColumn::L4gFileColumn(it) => it.into_syntax(),
            AnyL4gFileColumn::L4gFileNameColumn(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gFileColumn> for SyntaxElement {
    fn from(n: AnyL4gFileColumn) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gBogusFileDeclarator> for AnyL4gFileDeclarator {
    fn from(node: L4gBogusFileDeclarator) -> Self {
        Self::L4gBogusFileDeclarator(node)
    }
}
impl From<L4gFileDeclarator> for AnyL4gFileDeclarator {
    fn from(node: L4gFileDeclarator) -> Self {
        Self::L4gFileDeclarator(node)
    }
}
impl AstNode for AnyL4gFileDeclarator {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        L4gBogusFileDeclarator::KIND_SET.union(L4gFileDeclarator::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        matches!(kind, L4G_BOGUS_FILE_DECLARATOR | L4G_FILE_DECLARATOR)
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_BOGUS_FILE_DECLARATOR => {
                Self::L4gBogusFileDeclarator(L4gBogusFileDeclarator { syntax })
            }
            L4G_FILE_DECLARATOR => Self::L4gFileDeclarator(L4gFileDeclarator { syntax }),
            _ => return None,
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gBogusFileDeclarator(it) => it.syntax(),
            Self::L4gFileDeclarator(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gBogusFileDeclarator(it) => it.into_syntax(),
            Self::L4gFileDeclarator(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gFileDeclarator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::L4gBogusFileDeclarator(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gFileDeclarator(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gFileDeclarator> for SyntaxNode {
    fn from(n: AnyL4gFileDeclarator) -> Self {
        match n {
            AnyL4gFileDeclarator::L4gBogusFileDeclarator(it) => it.into_syntax(),
            AnyL4gFileDeclarator::L4gFileDeclarator(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gFileDeclarator> for SyntaxElement {
    fn from(n: AnyL4gFileDeclarator) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gDynamicFileName> for AnyL4gFileName {
    fn from(node: L4gDynamicFileName) -> Self {
        Self::L4gDynamicFileName(node)
    }
}
impl From<L4gLiteralName> for AnyL4gFileName {
    fn from(node: L4gLiteralName) -> Self {
        Self::L4gLiteralName(node)
    }
}
impl From<L4gQualifiedName> for AnyL4gFileName {
    fn from(node: L4gQualifiedName) -> Self {
        Self::L4gQualifiedName(node)
    }
}
impl From<L4gStringLiteralExpression> for AnyL4gFileName {
    fn from(node: L4gStringLiteralExpression) -> Self {
        Self::L4gStringLiteralExpression(node)
    }
}
impl AstNode for AnyL4gFileName {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> = L4gDynamicFileName::KIND_SET
        .union(L4gLiteralName::KIND_SET)
        .union(L4gQualifiedName::KIND_SET)
        .union(L4gStringLiteralExpression::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        matches!(
            kind,
            L4G_DYNAMIC_FILE_NAME
                | L4G_LITERAL_NAME
                | L4G_QUALIFIED_NAME
                | L4G_STRING_LITERAL_EXPRESSION
        )
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_DYNAMIC_FILE_NAME => Self::L4gDynamicFileName(L4gDynamicFileName { syntax }),
            L4G_LITERAL_NAME => Self::L4gLiteralName(L4gLiteralName { syntax }),
            L4G_QUALIFIED_NAME => Self::L4gQualifiedName(L4gQualifiedName { syntax }),
            L4G_STRING_LITERAL_EXPRESSION => {
                Self::L4gStringLiteralExpression(L4gStringLiteralExpression { syntax })
            }
            _ => return None,
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gDynamicFileName(it) => it.syntax(),
            Self::L4gLiteralName(it) => it.syntax(),
            Self::L4gQualifiedName(it) => it.syntax(),
            Self::L4gStringLiteralExpression(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gDynamicFileName(it) => it.into_syntax(),
            Self::L4gLiteralName(it) => it.into_syntax(),
            Self::L4gQualifiedName(it) => it.into_syntax(),
            Self::L4gStringLiteralExpression(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gFileName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::L4gDynamicFileName(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gLiteralName(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gQualifiedName(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gStringLiteralExpression(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gFileName> for SyntaxNode {
    fn from(n: AnyL4gFileName) -> Self {
        match n {
            AnyL4gFileName::L4gDynamicFileName(it) => it.into_syntax(),
            AnyL4gFileName::L4gLiteralName(it) => it.into_syntax(),
            AnyL4gFileName::L4gQualifiedName(it) => it.into_syntax(),
            AnyL4gFileName::L4gStringLiteralExpression(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gFileName> for SyntaxElement {
    fn from(n: AnyL4gFileName) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gFileSourceClause> for AnyL4gFileSource {
    fn from(node: L4gFileSourceClause) -> Self {
        Self::L4gFileSourceClause(node)
    }
}
impl From<L4gFileSystemSourceClause> for AnyL4gFileSource {
    fn from(node: L4gFileSystemSourceClause) -> Self {
        Self::L4gFileSystemSourceClause(node)
    }
}
impl AstNode for AnyL4gFileSource {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        L4gFileSourceClause::KIND_SET.union(L4gFileSystemSourceClause::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        matches!(kind, L4G_FILE_SOURCE_CLAUSE | L4G_FILE_SYSTEM_SOURCE_CLAUSE)
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_FILE_SOURCE_CLAUSE => Self::L4gFileSourceClause(L4gFileSourceClause { syntax }),
            L4G_FILE_SYSTEM_SOURCE_CLAUSE => {
                Self::L4gFileSystemSourceClause(L4gFileSystemSourceClause { syntax })
            }
            _ => return None,
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gFileSourceClause(it) => it.syntax(),
            Self::L4gFileSystemSourceClause(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gFileSourceClause(it) => it.into_syntax(),
            Self::L4gFileSystemSourceClause(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gFileSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::L4gFileSourceClause(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gFileSystemSourceClause(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gFileSource> for SyntaxNode {
    fn from(n: AnyL4gFileSource) -> Self {
        match n {
            AnyL4gFileSource::L4gFileSourceClause(it) => it.into_syntax(),
            AnyL4gFileSource::L4gFileSystemSourceClause(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gFileSource> for SyntaxElement {
    fn from(n: AnyL4gFileSource) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gBogusForColumn> for AnyL4gForColumn {
    fn from(node: L4gBogusForColumn) -> Self {
        Self::L4gBogusForColumn(node)
    }
}
impl From<L4gForColumn> for AnyL4gForColumn {
    fn from(node: L4gForColumn) -> Self {
        Self::L4gForColumn(node)
    }
}
impl AstNode for AnyL4gForColumn {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        L4gBogusForColumn::KIND_SET.union(L4gForColumn::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        matches!(kind, L4G_BOGUS_FOR_COLUMN | L4G_FOR_COLUMN)
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_BOGUS_FOR_COLUMN => Self::L4gBogusForColumn(L4gBogusForColumn { syntax }),
            L4G_FOR_COLUMN => Self::L4gForColumn(L4gForColumn { syntax }),
            _ => return None,
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gBogusForColumn(it) => it.syntax(),
            Self::L4gForColumn(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gBogusForColumn(it) => it.into_syntax(),
            Self::L4gForColumn(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gForColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::L4gBogusForColumn(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gForColumn(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gForColumn> for SyntaxNode {
    fn from(n: AnyL4gForColumn) -> Self {
        match n {
            AnyL4gForColumn::L4gBogusForColumn(it) => it.into_syntax(),
            AnyL4gForColumn::L4gForColumn(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gForColumn> for SyntaxElement {
    fn from(n: AnyL4gForColumn) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gForIndexHeader> for AnyL4gForHeader {
    fn from(node: L4gForIndexHeader) -> Self {
        Self::L4gForIndexHeader(node)
    }
}
impl From<L4gForKeyHeader> for AnyL4gForHeader {
    fn from(node: L4gForKeyHeader) -> Self {
        Self::L4gForKeyHeader(node)
    }
}
impl From<L4gForListHeader> for AnyL4gForHeader {
    fn from(node: L4gForListHeader) -> Self {
        Self::L4gForListHeader(node)
    }
}
impl From<L4gForSqlHeader> for AnyL4gForHeader {
    fn from(node: L4gForSqlHeader) -> Self {
        Self::L4gForSqlHeader(node)
    }
}
impl AstNode for AnyL4gForHeader {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> = L4gForIndexHeader::KIND_SET
        .union(L4gForKeyHeader::KIND_SET)
        .union(L4gForListHeader::KIND_SET)
        .union(L4gForSqlHeader::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        matches!(
            kind,
            L4G_FOR_INDEX_HEADER | L4G_FOR_KEY_HEADER | L4G_FOR_LIST_HEADER | L4G_FOR_SQL_HEADER
        )
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_FOR_INDEX_HEADER => Self::L4gForIndexHeader(L4gForIndexHeader { syntax }),
            L4G_FOR_KEY_HEADER => Self::L4gForKeyHeader(L4gForKeyHeader { syntax }),
            L4G_FOR_LIST_HEADER => Self::L4gForListHeader(L4gForListHeader { syntax }),
            L4G_FOR_SQL_HEADER => Self::L4gForSqlHeader(L4gForSqlHeader { syntax }),
            _ => return None,
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gForIndexHeader(it) => it.syntax(),
            Self::L4gForKeyHeader(it) => it.syntax(),
            Self::L4gForListHeader(it) => it.syntax(),
            Self::L4gForSqlHeader(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gForIndexHeader(it) => it.into_syntax(),
            Self::L4gForKeyHeader(it) => it.into_syntax(),
            Self::L4gForListHeader(it) => it.into_syntax(),
            Self::L4gForSqlHeader(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gForHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::L4gForIndexHeader(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gForKeyHeader(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gForListHeader(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gForSqlHeader(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gForHeader> for SyntaxNode {
    fn from(n: AnyL4gForHeader) -> Self {
        match n {
            AnyL4gForHeader::L4gForIndexHeader(it) => it.into_syntax(),
            AnyL4gForHeader::L4gForKeyHeader(it) => it.into_syntax(),
            AnyL4gForHeader::L4gForListHeader(it) => it.into_syntax(),
            AnyL4gForHeader::L4gForSqlHeader(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gForHeader> for SyntaxElement {
    fn from(n: AnyL4gForHeader) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gBogusMaskDeclarator> for AnyL4gMaskDeclarator {
    fn from(node: L4gBogusMaskDeclarator) -> Self {
        Self::L4gBogusMaskDeclarator(node)
    }
}
impl From<L4gMaskDeclarator> for AnyL4gMaskDeclarator {
    fn from(node: L4gMaskDeclarator) -> Self {
        Self::L4gMaskDeclarator(node)
    }
}
impl AstNode for AnyL4gMaskDeclarator {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        L4gBogusMaskDeclarator::KIND_SET.union(L4gMaskDeclarator::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        matches!(kind, L4G_BOGUS_MASK_DECLARATOR | L4G_MASK_DECLARATOR)
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_BOGUS_MASK_DECLARATOR => {
                Self::L4gBogusMaskDeclarator(L4gBogusMaskDeclarator { syntax })
            }
            L4G_MASK_DECLARATOR => Self::L4gMaskDeclarator(L4gMaskDeclarator { syntax }),
            _ => return None,
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gBogusMaskDeclarator(it) => it.syntax(),
            Self::L4gMaskDeclarator(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gBogusMaskDeclarator(it) => it.into_syntax(),
            Self::L4gMaskDeclarator(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gMaskDeclarator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::L4gBogusMaskDeclarator(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gMaskDeclarator(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gMaskDeclarator> for SyntaxNode {
    fn from(n: AnyL4gMaskDeclarator) -> Self {
        match n {
            AnyL4gMaskDeclarator::L4gBogusMaskDeclarator(it) => it.into_syntax(),
            AnyL4gMaskDeclarator::L4gMaskDeclarator(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gMaskDeclarator> for SyntaxElement {
    fn from(n: AnyL4gMaskDeclarator) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gBogusNamePart> for AnyL4gNamePart {
    fn from(node: L4gBogusNamePart) -> Self {
        Self::L4gBogusNamePart(node)
    }
}
impl From<L4gLiteralName> for AnyL4gNamePart {
    fn from(node: L4gLiteralName) -> Self {
        Self::L4gLiteralName(node)
    }
}
impl AstNode for AnyL4gNamePart {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        L4gBogusNamePart::KIND_SET.union(L4gLiteralName::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        matches!(kind, L4G_BOGUS_NAME_PART | L4G_LITERAL_NAME)
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_BOGUS_NAME_PART => Self::L4gBogusNamePart(L4gBogusNamePart { syntax }),
            L4G_LITERAL_NAME => Self::L4gLiteralName(L4gLiteralName { syntax }),
            _ => return None,
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gBogusNamePart(it) => it.syntax(),
            Self::L4gLiteralName(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gBogusNamePart(it) => it.into_syntax(),
            Self::L4gLiteralName(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gNamePart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::L4gBogusNamePart(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gLiteralName(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gNamePart> for SyntaxNode {
    fn from(n: AnyL4gNamePart) -> Self {
        match n {
            AnyL4gNamePart::L4gBogusNamePart(it) => it.into_syntax(),
            AnyL4gNamePart::L4gLiteralName(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gNamePart> for SyntaxElement {
    fn from(n: AnyL4gNamePart) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gBogusParameter> for AnyL4gParameter {
    fn from(node: L4gBogusParameter) -> Self {
        Self::L4gBogusParameter(node)
    }
}
impl From<L4gNameBinding> for AnyL4gParameter {
    fn from(node: L4gNameBinding) -> Self {
        Self::L4gNameBinding(node)
    }
}
impl AstNode for AnyL4gParameter {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        L4gBogusParameter::KIND_SET.union(L4gNameBinding::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        matches!(kind, L4G_BOGUS_PARAMETER | L4G_NAME_BINDING)
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_BOGUS_PARAMETER => Self::L4gBogusParameter(L4gBogusParameter { syntax }),
            L4G_NAME_BINDING => Self::L4gNameBinding(L4gNameBinding { syntax }),
            _ => return None,
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gBogusParameter(it) => it.syntax(),
            Self::L4gNameBinding(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gBogusParameter(it) => it.into_syntax(),
            Self::L4gNameBinding(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gParameter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::L4gBogusParameter(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gNameBinding(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gParameter> for SyntaxNode {
    fn from(n: AnyL4gParameter) -> Self {
        match n {
            AnyL4gParameter::L4gBogusParameter(it) => it.into_syntax(),
            AnyL4gParameter::L4gNameBinding(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gParameter> for SyntaxElement {
    fn from(n: AnyL4gParameter) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gAssignmentStatement> for AnyL4gStatement {
    fn from(node: L4gAssignmentStatement) -> Self {
        Self::L4gAssignmentStatement(node)
    }
}
impl From<L4gBogusStatement> for AnyL4gStatement {
    fn from(node: L4gBogusStatement) -> Self {
        Self::L4gBogusStatement(node)
    }
}
impl From<L4gCallStatement> for AnyL4gStatement {
    fn from(node: L4gCallStatement) -> Self {
        Self::L4gCallStatement(node)
    }
}
impl From<L4gCaseStatement> for AnyL4gStatement {
    fn from(node: L4gCaseStatement) -> Self {
        Self::L4gCaseStatement(node)
    }
}
impl From<L4gCommandStatement> for AnyL4gStatement {
    fn from(node: L4gCommandStatement) -> Self {
        Self::L4gCommandStatement(node)
    }
}
impl From<L4gControlDeclarationStatement> for AnyL4gStatement {
    fn from(node: L4gControlDeclarationStatement) -> Self {
        Self::L4gControlDeclarationStatement(node)
    }
}
impl From<L4gDatabaseStatement> for AnyL4gStatement {
    fn from(node: L4gDatabaseStatement) -> Self {
        Self::L4gDatabaseStatement(node)
    }
}
impl From<L4gDeclarationStatement> for AnyL4gStatement {
    fn from(node: L4gDeclarationStatement) -> Self {
        Self::L4gDeclarationStatement(node)
    }
}
impl From<L4gEndStatement> for AnyL4gStatement {
    fn from(node: L4gEndStatement) -> Self {
        Self::L4gEndStatement(node)
    }
}
impl From<L4gExpressionStatement> for AnyL4gStatement {
    fn from(node: L4gExpressionStatement) -> Self {
        Self::L4gExpressionStatement(node)
    }
}
impl From<L4gFileColumnsDeclarationStatement> for AnyL4gStatement {
    fn from(node: L4gFileColumnsDeclarationStatement) -> Self {
        Self::L4gFileColumnsDeclarationStatement(node)
    }
}
impl From<L4gFileDeclarationStatement> for AnyL4gStatement {
    fn from(node: L4gFileDeclarationStatement) -> Self {
        Self::L4gFileDeclarationStatement(node)
    }
}
impl From<L4gForStatement> for AnyL4gStatement {
    fn from(node: L4gForStatement) -> Self {
        Self::L4gForStatement(node)
    }
}
impl From<L4gGosubStatement> for AnyL4gStatement {
    fn from(node: L4gGosubStatement) -> Self {
        Self::L4gGosubStatement(node)
    }
}
impl From<L4gGotoStatement> for AnyL4gStatement {
    fn from(node: L4gGotoStatement) -> Self {
        Self::L4gGotoStatement(node)
    }
}
impl From<L4gIfStatement> for AnyL4gStatement {
    fn from(node: L4gIfStatement) -> Self {
        Self::L4gIfStatement(node)
    }
}
impl From<L4gLabelBlock> for AnyL4gStatement {
    fn from(node: L4gLabelBlock) -> Self {
        Self::L4gLabelBlock(node)
    }
}
impl From<L4gLabelStatement> for AnyL4gStatement {
    fn from(node: L4gLabelStatement) -> Self {
        Self::L4gLabelStatement(node)
    }
}
impl From<L4gLockStatement> for AnyL4gStatement {
    fn from(node: L4gLockStatement) -> Self {
        Self::L4gLockStatement(node)
    }
}
impl From<L4gMaskDeclarationStatement> for AnyL4gStatement {
    fn from(node: L4gMaskDeclarationStatement) -> Self {
        Self::L4gMaskDeclarationStatement(node)
    }
}
impl From<L4gOnErrorStatement> for AnyL4gStatement {
    fn from(node: L4gOnErrorStatement) -> Self {
        Self::L4gOnErrorStatement(node)
    }
}
impl From<L4gOnEventCallStatement> for AnyL4gStatement {
    fn from(node: L4gOnEventCallStatement) -> Self {
        Self::L4gOnEventCallStatement(node)
    }
}
impl From<L4gOnEventGosubStatement> for AnyL4gStatement {
    fn from(node: L4gOnEventGosubStatement) -> Self {
        Self::L4gOnEventGosubStatement(node)
    }
}
impl From<L4gRepeatStatement> for AnyL4gStatement {
    fn from(node: L4gRepeatStatement) -> Self {
        Self::L4gRepeatStatement(node)
    }
}
impl From<L4gReturnStatement> for AnyL4gStatement {
    fn from(node: L4gReturnStatement) -> Self {
        Self::L4gReturnStatement(node)
    }
}
impl From<L4gStatementSeparator> for AnyL4gStatement {
    fn from(node: L4gStatementSeparator) -> Self {
        Self::L4gStatementSeparator(node)
    }
}
impl From<L4gSubprogStatement> for AnyL4gStatement {
    fn from(node: L4gSubprogStatement) -> Self {
        Self::L4gSubprogStatement(node)
    }
}
impl From<L4gTitledStatement> for AnyL4gStatement {
    fn from(node: L4gTitledStatement) -> Self {
        Self::L4gTitledStatement(node)
    }
}
impl From<L4gTransactionBlock> for AnyL4gStatement {
    fn from(node: L4gTransactionBlock) -> Self {
        Self::L4gTransactionBlock(node)
    }
}
impl From<L4gTypedDeclarationStatement> for AnyL4gStatement {
    fn from(node: L4gTypedDeclarationStatement) -> Self {
        Self::L4gTypedDeclarationStatement(node)
    }
}
impl From<L4gWhileStatement> for AnyL4gStatement {
    fn from(node: L4gWhileStatement) -> Self {
        Self::L4gWhileStatement(node)
    }
}
impl AstNode for AnyL4gStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> = L4gAssignmentStatement::KIND_SET
        .union(L4gBogusStatement::KIND_SET)
        .union(L4gCallStatement::KIND_SET)
        .union(L4gCaseStatement::KIND_SET)
        .union(L4gCommandStatement::KIND_SET)
        .union(L4gControlDeclarationStatement::KIND_SET)
        .union(L4gDatabaseStatement::KIND_SET)
        .union(L4gDeclarationStatement::KIND_SET)
        .union(L4gEndStatement::KIND_SET)
        .union(L4gExpressionStatement::KIND_SET)
        .union(L4gFileColumnsDeclarationStatement::KIND_SET)
        .union(L4gFileDeclarationStatement::KIND_SET)
        .union(L4gForStatement::KIND_SET)
        .union(L4gGosubStatement::KIND_SET)
        .union(L4gGotoStatement::KIND_SET)
        .union(L4gIfStatement::KIND_SET)
        .union(L4gLabelBlock::KIND_SET)
        .union(L4gLabelStatement::KIND_SET)
        .union(L4gLockStatement::KIND_SET)
        .union(L4gMaskDeclarationStatement::KIND_SET)
        .union(L4gOnErrorStatement::KIND_SET)
        .union(L4gOnEventCallStatement::KIND_SET)
        .union(L4gOnEventGosubStatement::KIND_SET)
        .union(L4gRepeatStatement::KIND_SET)
        .union(L4gReturnStatement::KIND_SET)
        .union(L4gStatementSeparator::KIND_SET)
        .union(L4gSubprogStatement::KIND_SET)
        .union(L4gTitledStatement::KIND_SET)
        .union(L4gTransactionBlock::KIND_SET)
        .union(L4gTypedDeclarationStatement::KIND_SET)
        .union(L4gWhileStatement::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        matches!(
            kind,
            L4G_ASSIGNMENT_STATEMENT
                | L4G_BOGUS_STATEMENT
                | L4G_CALL_STATEMENT
                | L4G_CASE_STATEMENT
                | L4G_COMMAND_STATEMENT
                | L4G_CONTROL_DECLARATION_STATEMENT
                | L4G_DATABASE_STATEMENT
                | L4G_DECLARATION_STATEMENT
                | L4G_END_STATEMENT
                | L4G_EXPRESSION_STATEMENT
                | L4G_FILE_COLUMNS_DECLARATION_STATEMENT
                | L4G_FILE_DECLARATION_STATEMENT
                | L4G_FOR_STATEMENT
                | L4G_GOSUB_STATEMENT
                | L4G_GOTO_STATEMENT
                | L4G_IF_STATEMENT
                | L4G_LABEL_BLOCK
                | L4G_LABEL_STATEMENT
                | L4G_LOCK_STATEMENT
                | L4G_MASK_DECLARATION_STATEMENT
                | L4G_ON_ERROR_STATEMENT
                | L4G_ON_EVENT_CALL_STATEMENT
                | L4G_ON_EVENT_GOSUB_STATEMENT
                | L4G_REPEAT_STATEMENT
                | L4G_RETURN_STATEMENT
                | L4G_STATEMENT_SEPARATOR
                | L4G_SUBPROG_STATEMENT
                | L4G_TITLED_STATEMENT
                | L4G_TRANSACTION_BLOCK
                | L4G_TYPED_DECLARATION_STATEMENT
                | L4G_WHILE_STATEMENT
        )
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_ASSIGNMENT_STATEMENT => {
                Self::L4gAssignmentStatement(L4gAssignmentStatement { syntax })
            }
            L4G_BOGUS_STATEMENT => Self::L4gBogusStatement(L4gBogusStatement { syntax }),
            L4G_CALL_STATEMENT => Self::L4gCallStatement(L4gCallStatement { syntax }),
            L4G_CASE_STATEMENT => Self::L4gCaseStatement(L4gCaseStatement { syntax }),
            L4G_COMMAND_STATEMENT => Self::L4gCommandStatement(L4gCommandStatement { syntax }),
            L4G_CONTROL_DECLARATION_STATEMENT => {
                Self::L4gControlDeclarationStatement(L4gControlDeclarationStatement { syntax })
            }
            L4G_DATABASE_STATEMENT => Self::L4gDatabaseStatement(L4gDatabaseStatement { syntax }),
            L4G_DECLARATION_STATEMENT => {
                Self::L4gDeclarationStatement(L4gDeclarationStatement { syntax })
            }
            L4G_END_STATEMENT => Self::L4gEndStatement(L4gEndStatement { syntax }),
            L4G_EXPRESSION_STATEMENT => {
                Self::L4gExpressionStatement(L4gExpressionStatement { syntax })
            }
            L4G_FILE_COLUMNS_DECLARATION_STATEMENT => {
                Self::L4gFileColumnsDeclarationStatement(L4gFileColumnsDeclarationStatement {
                    syntax,
                })
            }
            L4G_FILE_DECLARATION_STATEMENT => {
                Self::L4gFileDeclarationStatement(L4gFileDeclarationStatement { syntax })
            }
            L4G_FOR_STATEMENT => Self::L4gForStatement(L4gForStatement { syntax }),
            L4G_GOSUB_STATEMENT => Self::L4gGosubStatement(L4gGosubStatement { syntax }),
            L4G_GOTO_STATEMENT => Self::L4gGotoStatement(L4gGotoStatement { syntax }),
            L4G_IF_STATEMENT => Self::L4gIfStatement(L4gIfStatement { syntax }),
            L4G_LABEL_BLOCK => Self::L4gLabelBlock(L4gLabelBlock { syntax }),
            L4G_LABEL_STATEMENT => Self::L4gLabelStatement(L4gLabelStatement { syntax }),
            L4G_LOCK_STATEMENT => Self::L4gLockStatement(L4gLockStatement { syntax }),
            L4G_MASK_DECLARATION_STATEMENT => {
                Self::L4gMaskDeclarationStatement(L4gMaskDeclarationStatement { syntax })
            }
            L4G_ON_ERROR_STATEMENT => Self::L4gOnErrorStatement(L4gOnErrorStatement { syntax }),
            L4G_ON_EVENT_CALL_STATEMENT => {
                Self::L4gOnEventCallStatement(L4gOnEventCallStatement { syntax })
            }
            L4G_ON_EVENT_GOSUB_STATEMENT => {
                Self::L4gOnEventGosubStatement(L4gOnEventGosubStatement { syntax })
            }
            L4G_REPEAT_STATEMENT => Self::L4gRepeatStatement(L4gRepeatStatement { syntax }),
            L4G_RETURN_STATEMENT => Self::L4gReturnStatement(L4gReturnStatement { syntax }),
            L4G_STATEMENT_SEPARATOR => {
                Self::L4gStatementSeparator(L4gStatementSeparator { syntax })
            }
            L4G_SUBPROG_STATEMENT => Self::L4gSubprogStatement(L4gSubprogStatement { syntax }),
            L4G_TITLED_STATEMENT => Self::L4gTitledStatement(L4gTitledStatement { syntax }),
            L4G_TRANSACTION_BLOCK => Self::L4gTransactionBlock(L4gTransactionBlock { syntax }),
            L4G_TYPED_DECLARATION_STATEMENT => {
                Self::L4gTypedDeclarationStatement(L4gTypedDeclarationStatement { syntax })
            }
            L4G_WHILE_STATEMENT => Self::L4gWhileStatement(L4gWhileStatement { syntax }),
            _ => return None,
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gAssignmentStatement(it) => it.syntax(),
            Self::L4gBogusStatement(it) => it.syntax(),
            Self::L4gCallStatement(it) => it.syntax(),
            Self::L4gCaseStatement(it) => it.syntax(),
            Self::L4gCommandStatement(it) => it.syntax(),
            Self::L4gControlDeclarationStatement(it) => it.syntax(),
            Self::L4gDatabaseStatement(it) => it.syntax(),
            Self::L4gDeclarationStatement(it) => it.syntax(),
            Self::L4gEndStatement(it) => it.syntax(),
            Self::L4gExpressionStatement(it) => it.syntax(),
            Self::L4gFileColumnsDeclarationStatement(it) => it.syntax(),
            Self::L4gFileDeclarationStatement(it) => it.syntax(),
            Self::L4gForStatement(it) => it.syntax(),
            Self::L4gGosubStatement(it) => it.syntax(),
            Self::L4gGotoStatement(it) => it.syntax(),
            Self::L4gIfStatement(it) => it.syntax(),
            Self::L4gLabelBlock(it) => it.syntax(),
            Self::L4gLabelStatement(it) => it.syntax(),
            Self::L4gLockStatement(it) => it.syntax(),
            Self::L4gMaskDeclarationStatement(it) => it.syntax(),
            Self::L4gOnErrorStatement(it) => it.syntax(),
            Self::L4gOnEventCallStatement(it) => it.syntax(),
            Self::L4gOnEventGosubStatement(it) => it.syntax(),
            Self::L4gRepeatStatement(it) => it.syntax(),
            Self::L4gReturnStatement(it) => it.syntax(),
            Self::L4gStatementSeparator(it) => it.syntax(),
            Self::L4gSubprogStatement(it) => it.syntax(),
            Self::L4gTitledStatement(it) => it.syntax(),
            Self::L4gTransactionBlock(it) => it.syntax(),
            Self::L4gTypedDeclarationStatement(it) => it.syntax(),
            Self::L4gWhileStatement(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gAssignmentStatement(it) => it.into_syntax(),
            Self::L4gBogusStatement(it) => it.into_syntax(),
            Self::L4gCallStatement(it) => it.into_syntax(),
            Self::L4gCaseStatement(it) => it.into_syntax(),
            Self::L4gCommandStatement(it) => it.into_syntax(),
            Self::L4gControlDeclarationStatement(it) => it.into_syntax(),
            Self::L4gDatabaseStatement(it) => it.into_syntax(),
            Self::L4gDeclarationStatement(it) => it.into_syntax(),
            Self::L4gEndStatement(it) => it.into_syntax(),
            Self::L4gExpressionStatement(it) => it.into_syntax(),
            Self::L4gFileColumnsDeclarationStatement(it) => it.into_syntax(),
            Self::L4gFileDeclarationStatement(it) => it.into_syntax(),
            Self::L4gForStatement(it) => it.into_syntax(),
            Self::L4gGosubStatement(it) => it.into_syntax(),
            Self::L4gGotoStatement(it) => it.into_syntax(),
            Self::L4gIfStatement(it) => it.into_syntax(),
            Self::L4gLabelBlock(it) => it.into_syntax(),
            Self::L4gLabelStatement(it) => it.into_syntax(),
            Self::L4gLockStatement(it) => it.into_syntax(),
            Self::L4gMaskDeclarationStatement(it) => it.into_syntax(),
            Self::L4gOnErrorStatement(it) => it.into_syntax(),
            Self::L4gOnEventCallStatement(it) => it.into_syntax(),
            Self::L4gOnEventGosubStatement(it) => it.into_syntax(),
            Self::L4gRepeatStatement(it) => it.into_syntax(),
            Self::L4gReturnStatement(it) => it.into_syntax(),
            Self::L4gStatementSeparator(it) => it.into_syntax(),
            Self::L4gSubprogStatement(it) => it.into_syntax(),
            Self::L4gTitledStatement(it) => it.into_syntax(),
            Self::L4gTransactionBlock(it) => it.into_syntax(),
            Self::L4gTypedDeclarationStatement(it) => it.into_syntax(),
            Self::L4gWhileStatement(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::L4gAssignmentStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gBogusStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gCallStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gCaseStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gCommandStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gControlDeclarationStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gDatabaseStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gDeclarationStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gEndStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gExpressionStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gFileColumnsDeclarationStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gFileDeclarationStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gForStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gGosubStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gGotoStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gIfStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gLabelBlock(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gLabelStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gLockStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gMaskDeclarationStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gOnErrorStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gOnEventCallStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gOnEventGosubStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gRepeatStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gReturnStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gStatementSeparator(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gSubprogStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gTitledStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gTransactionBlock(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gTypedDeclarationStatement(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gWhileStatement(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gStatement> for SyntaxNode {
    fn from(n: AnyL4gStatement) -> Self {
        match n {
            AnyL4gStatement::L4gAssignmentStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gBogusStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gCallStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gCaseStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gCommandStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gControlDeclarationStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gDatabaseStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gDeclarationStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gEndStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gExpressionStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gFileColumnsDeclarationStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gFileDeclarationStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gForStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gGosubStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gGotoStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gIfStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gLabelBlock(it) => it.into_syntax(),
            AnyL4gStatement::L4gLabelStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gLockStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gMaskDeclarationStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gOnErrorStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gOnEventCallStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gOnEventGosubStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gRepeatStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gReturnStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gStatementSeparator(it) => it.into_syntax(),
            AnyL4gStatement::L4gSubprogStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gTitledStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gTransactionBlock(it) => it.into_syntax(),
            AnyL4gStatement::L4gTypedDeclarationStatement(it) => it.into_syntax(),
            AnyL4gStatement::L4gWhileStatement(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gStatement> for SyntaxElement {
    fn from(n: AnyL4gStatement) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl From<L4gWithAssignment> for AnyL4gWithOperand {
    fn from(node: L4gWithAssignment) -> Self {
        Self::L4gWithAssignment(node)
    }
}
impl AstNode for AnyL4gWithOperand {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        AnyL4gExpression::KIND_SET.union(L4gWithAssignment::KIND_SET);
    fn can_cast(kind: SyntaxKind) -> bool {
        match kind {
            L4G_WITH_ASSIGNMENT => true,
            k if AnyL4gExpression::can_cast(k) => true,
            _ => false,
        }
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        let res = match syntax.kind() {
            L4G_WITH_ASSIGNMENT => Self::L4gWithAssignment(L4gWithAssignment { syntax }),
            _ => {
                if let Some(any_l4g_expression) = AnyL4gExpression::cast(syntax) {
                    return Some(Self::AnyL4gExpression(any_l4g_expression));
                }
                return None;
            }
        };
        Some(res)
    }
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::L4gWithAssignment(it) => it.syntax(),
            Self::AnyL4gExpression(it) => it.syntax(),
        }
    }
    fn into_syntax(self) -> SyntaxNode {
        match self {
            Self::L4gWithAssignment(it) => it.into_syntax(),
            Self::AnyL4gExpression(it) => it.into_syntax(),
        }
    }
}
impl std::fmt::Debug for AnyL4gWithOperand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AnyL4gExpression(it) => std::fmt::Debug::fmt(it, f),
            Self::L4gWithAssignment(it) => std::fmt::Debug::fmt(it, f),
        }
    }
}
impl From<AnyL4gWithOperand> for SyntaxNode {
    fn from(n: AnyL4gWithOperand) -> Self {
        match n {
            AnyL4gWithOperand::AnyL4gExpression(it) => it.into_syntax(),
            AnyL4gWithOperand::L4gWithAssignment(it) => it.into_syntax(),
        }
    }
}
impl From<AnyL4gWithOperand> for SyntaxElement {
    fn from(n: AnyL4gWithOperand) -> Self {
        let node: SyntaxNode = n.into();
        node.into()
    }
}
impl std::fmt::Display for AnyL4gCallTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gCaseClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gCommandArgument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gControlClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gDeclarator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gDeclaratorUsing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gDimensionBound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gFileColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gFileDeclarator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gFileName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gFileSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gForColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gForHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gMaskDeclarator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gNamePart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gParameter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for AnyL4gWithOperand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gAliasBinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gAliasReference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gAllocGroupClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gArguments {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gAsAliasClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gAsClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gAssignmentStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gBinaryExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gCallExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gCallStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gCallWithClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gCaseStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gClassPrefix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gClassReference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gCommandClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gCommandPunctuation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gCommandStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gControlBoxClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gControlColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gControlColumnUsing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gControlDeclarationStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gControlFolderClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gControlMaskClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gControlWithClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gControlWordClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gDatabaseKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gDatabaseStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gDateLiteralExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gDeclarationStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gDeclarator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gDimension {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gDynamicCallTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gDynamicFileName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gDynamicFuncExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gDynamicUsingClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gElseClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gElsifClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gEndStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gExpressionStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gFieldReference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gFileColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gFileColumnsDeclarationStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gFileDeclarationStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gFileDeclarator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gFileNameColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gFileSourceClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gFileSystemSourceClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gForColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gForColumns {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gForIndexHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gForKeyHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gForListHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gForSqlHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gForStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gFromClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gFuncExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gGosubStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gGotoStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gHandlerTitle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gIfStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gJavaBridgeCallExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gKeyValueExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gLabelBinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gLabelBlock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gLabelReference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gLabelStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gLegacyAllocGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gLiteralName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gLockStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gMaskDeclarationStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gMaskDeclarator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gMemberExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gNameBinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gNameReference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gNewInstanceExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gNextClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gNumberLiteralExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gOmittedBound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gOnErrorStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gOnEventCallStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gOnEventGosubStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gOrderByClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gOrderByKeyClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gOrderByPartsClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gOrderKeyPart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gOrderWithClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gParameters {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gParenthesizedExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gQualifiedName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gRangeExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gReadMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gRepeatStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gReturnStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gRoot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gSizeClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gSizedClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gSqlClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gStatementSeparator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gStepClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gStringLiteralExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gSubprogStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gTitledStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gToClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gTransactionBlock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gTypedDeclarationStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gUnaryExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gUntilClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gUsingClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gWhenClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gWhenDefaultClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gWhereClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gWhileStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gWithAssignment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
impl std::fmt::Display for L4gWithClause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.syntax(), f)
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub struct L4gBogus {
    syntax: SyntaxNode,
}
impl L4gBogus {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn items(&self) -> SyntaxElementChildren {
        support::elements(&self.syntax)
    }
}
impl AstNode for L4gBogus {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_BOGUS as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_BOGUS
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gBogus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("L4gBogus")
            .field("items", &DebugSyntaxElementChildren(self.items()))
            .finish()
    }
}
impl From<L4gBogus> for SyntaxNode {
    fn from(n: L4gBogus) -> Self {
        n.syntax
    }
}
impl From<L4gBogus> for SyntaxElement {
    fn from(n: L4gBogus) -> Self {
        n.syntax.into()
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub struct L4gBogusDeclarator {
    syntax: SyntaxNode,
}
impl L4gBogusDeclarator {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn items(&self) -> SyntaxElementChildren {
        support::elements(&self.syntax)
    }
}
impl AstNode for L4gBogusDeclarator {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_BOGUS_DECLARATOR as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_BOGUS_DECLARATOR
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gBogusDeclarator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("L4gBogusDeclarator")
            .field("items", &DebugSyntaxElementChildren(self.items()))
            .finish()
    }
}
impl From<L4gBogusDeclarator> for SyntaxNode {
    fn from(n: L4gBogusDeclarator) -> Self {
        n.syntax
    }
}
impl From<L4gBogusDeclarator> for SyntaxElement {
    fn from(n: L4gBogusDeclarator) -> Self {
        n.syntax.into()
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub struct L4gBogusExpression {
    syntax: SyntaxNode,
}
impl L4gBogusExpression {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn items(&self) -> SyntaxElementChildren {
        support::elements(&self.syntax)
    }
}
impl AstNode for L4gBogusExpression {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_BOGUS_EXPRESSION as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_BOGUS_EXPRESSION
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gBogusExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("L4gBogusExpression")
            .field("items", &DebugSyntaxElementChildren(self.items()))
            .finish()
    }
}
impl From<L4gBogusExpression> for SyntaxNode {
    fn from(n: L4gBogusExpression) -> Self {
        n.syntax
    }
}
impl From<L4gBogusExpression> for SyntaxElement {
    fn from(n: L4gBogusExpression) -> Self {
        n.syntax.into()
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub struct L4gBogusFileColumn {
    syntax: SyntaxNode,
}
impl L4gBogusFileColumn {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn items(&self) -> SyntaxElementChildren {
        support::elements(&self.syntax)
    }
}
impl AstNode for L4gBogusFileColumn {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_BOGUS_FILE_COLUMN as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_BOGUS_FILE_COLUMN
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gBogusFileColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("L4gBogusFileColumn")
            .field("items", &DebugSyntaxElementChildren(self.items()))
            .finish()
    }
}
impl From<L4gBogusFileColumn> for SyntaxNode {
    fn from(n: L4gBogusFileColumn) -> Self {
        n.syntax
    }
}
impl From<L4gBogusFileColumn> for SyntaxElement {
    fn from(n: L4gBogusFileColumn) -> Self {
        n.syntax.into()
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub struct L4gBogusFileDeclarator {
    syntax: SyntaxNode,
}
impl L4gBogusFileDeclarator {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn items(&self) -> SyntaxElementChildren {
        support::elements(&self.syntax)
    }
}
impl AstNode for L4gBogusFileDeclarator {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_BOGUS_FILE_DECLARATOR as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_BOGUS_FILE_DECLARATOR
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gBogusFileDeclarator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("L4gBogusFileDeclarator")
            .field("items", &DebugSyntaxElementChildren(self.items()))
            .finish()
    }
}
impl From<L4gBogusFileDeclarator> for SyntaxNode {
    fn from(n: L4gBogusFileDeclarator) -> Self {
        n.syntax
    }
}
impl From<L4gBogusFileDeclarator> for SyntaxElement {
    fn from(n: L4gBogusFileDeclarator) -> Self {
        n.syntax.into()
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub struct L4gBogusForColumn {
    syntax: SyntaxNode,
}
impl L4gBogusForColumn {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn items(&self) -> SyntaxElementChildren {
        support::elements(&self.syntax)
    }
}
impl AstNode for L4gBogusForColumn {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_BOGUS_FOR_COLUMN as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_BOGUS_FOR_COLUMN
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gBogusForColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("L4gBogusForColumn")
            .field("items", &DebugSyntaxElementChildren(self.items()))
            .finish()
    }
}
impl From<L4gBogusForColumn> for SyntaxNode {
    fn from(n: L4gBogusForColumn) -> Self {
        n.syntax
    }
}
impl From<L4gBogusForColumn> for SyntaxElement {
    fn from(n: L4gBogusForColumn) -> Self {
        n.syntax.into()
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub struct L4gBogusMaskDeclarator {
    syntax: SyntaxNode,
}
impl L4gBogusMaskDeclarator {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn items(&self) -> SyntaxElementChildren {
        support::elements(&self.syntax)
    }
}
impl AstNode for L4gBogusMaskDeclarator {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_BOGUS_MASK_DECLARATOR as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_BOGUS_MASK_DECLARATOR
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gBogusMaskDeclarator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("L4gBogusMaskDeclarator")
            .field("items", &DebugSyntaxElementChildren(self.items()))
            .finish()
    }
}
impl From<L4gBogusMaskDeclarator> for SyntaxNode {
    fn from(n: L4gBogusMaskDeclarator) -> Self {
        n.syntax
    }
}
impl From<L4gBogusMaskDeclarator> for SyntaxElement {
    fn from(n: L4gBogusMaskDeclarator) -> Self {
        n.syntax.into()
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub struct L4gBogusNamePart {
    syntax: SyntaxNode,
}
impl L4gBogusNamePart {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn items(&self) -> SyntaxElementChildren {
        support::elements(&self.syntax)
    }
}
impl AstNode for L4gBogusNamePart {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_BOGUS_NAME_PART as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_BOGUS_NAME_PART
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gBogusNamePart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("L4gBogusNamePart")
            .field("items", &DebugSyntaxElementChildren(self.items()))
            .finish()
    }
}
impl From<L4gBogusNamePart> for SyntaxNode {
    fn from(n: L4gBogusNamePart) -> Self {
        n.syntax
    }
}
impl From<L4gBogusNamePart> for SyntaxElement {
    fn from(n: L4gBogusNamePart) -> Self {
        n.syntax.into()
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub struct L4gBogusParameter {
    syntax: SyntaxNode,
}
impl L4gBogusParameter {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn items(&self) -> SyntaxElementChildren {
        support::elements(&self.syntax)
    }
}
impl AstNode for L4gBogusParameter {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_BOGUS_PARAMETER as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_BOGUS_PARAMETER
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gBogusParameter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("L4gBogusParameter")
            .field("items", &DebugSyntaxElementChildren(self.items()))
            .finish()
    }
}
impl From<L4gBogusParameter> for SyntaxNode {
    fn from(n: L4gBogusParameter) -> Self {
        n.syntax
    }
}
impl From<L4gBogusParameter> for SyntaxElement {
    fn from(n: L4gBogusParameter) -> Self {
        n.syntax.into()
    }
}
#[derive(Clone, PartialEq, Eq, Hash, Serialize)]
pub struct L4gBogusStatement {
    syntax: SyntaxNode,
}
impl L4gBogusStatement {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub const unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self { syntax }
    }
    pub fn items(&self) -> SyntaxElementChildren {
        support::elements(&self.syntax)
    }
}
impl AstNode for L4gBogusStatement {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_BOGUS_STATEMENT as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_BOGUS_STATEMENT
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self { syntax })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        &self.syntax
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax
    }
}
impl std::fmt::Debug for L4gBogusStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("L4gBogusStatement")
            .field("items", &DebugSyntaxElementChildren(self.items()))
            .finish()
    }
}
impl From<L4gBogusStatement> for SyntaxNode {
    fn from(n: L4gBogusStatement) -> Self {
        n.syntax
    }
}
impl From<L4gBogusStatement> for SyntaxElement {
    fn from(n: L4gBogusStatement) -> Self {
        n.syntax.into()
    }
}
biome_rowan::declare_node_union! { pub AnyL4gBogusNode = L4gBogus | L4gBogusDeclarator | L4gBogusExpression | L4gBogusFileColumn | L4gBogusFileDeclarator | L4gBogusForColumn | L4gBogusMaskDeclarator | L4gBogusNamePart | L4gBogusParameter | L4gBogusStatement }
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gCaseClauseList {
    syntax_list: SyntaxList,
}
impl L4gCaseClauseList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gCaseClauseList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CASE_CLAUSE_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CASE_CLAUSE_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gCaseClauseList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstNodeList for L4gCaseClauseList {
    type Language = Language;
    type Node = AnyL4gCaseClause;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gCaseClauseList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gCaseClauseList ")?;
        f.debug_list().entries(self.iter()).finish()
    }
}
impl IntoIterator for &L4gCaseClauseList {
    type Item = AnyL4gCaseClause;
    type IntoIter = AstNodeListIterator<Language, AnyL4gCaseClause>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for L4gCaseClauseList {
    type Item = AnyL4gCaseClause;
    type IntoIter = AstNodeListIterator<Language, AnyL4gCaseClause>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gClauseList {
    syntax_list: SyntaxList,
}
impl L4gClauseList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gClauseList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CLAUSE_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CLAUSE_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gClauseList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstNodeList for L4gClauseList {
    type Language = Language;
    type Node = AnyL4gClause;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gClauseList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gClauseList ")?;
        f.debug_list().entries(self.iter()).finish()
    }
}
impl IntoIterator for &L4gClauseList {
    type Item = AnyL4gClause;
    type IntoIter = AstNodeListIterator<Language, AnyL4gClause>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for L4gClauseList {
    type Item = AnyL4gClause;
    type IntoIter = AstNodeListIterator<Language, AnyL4gClause>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gCommandArgumentList {
    syntax_list: SyntaxList,
}
impl L4gCommandArgumentList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gCommandArgumentList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_COMMAND_ARGUMENT_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_COMMAND_ARGUMENT_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gCommandArgumentList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstNodeList for L4gCommandArgumentList {
    type Language = Language;
    type Node = AnyL4gCommandArgument;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gCommandArgumentList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gCommandArgumentList ")?;
        f.debug_list().entries(self.iter()).finish()
    }
}
impl IntoIterator for &L4gCommandArgumentList {
    type Item = AnyL4gCommandArgument;
    type IntoIter = AstNodeListIterator<Language, AnyL4gCommandArgument>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for L4gCommandArgumentList {
    type Item = AnyL4gCommandArgument;
    type IntoIter = AstNodeListIterator<Language, AnyL4gCommandArgument>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gControlClauseList {
    syntax_list: SyntaxList,
}
impl L4gControlClauseList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gControlClauseList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CONTROL_CLAUSE_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CONTROL_CLAUSE_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gControlClauseList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstNodeList for L4gControlClauseList {
    type Language = Language;
    type Node = AnyL4gControlClause;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gControlClauseList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gControlClauseList ")?;
        f.debug_list().entries(self.iter()).finish()
    }
}
impl IntoIterator for &L4gControlClauseList {
    type Item = AnyL4gControlClause;
    type IntoIter = AstNodeListIterator<Language, AnyL4gControlClause>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for L4gControlClauseList {
    type Item = AnyL4gControlClause;
    type IntoIter = AstNodeListIterator<Language, AnyL4gControlClause>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gControlColumnList {
    syntax_list: SyntaxList,
}
impl L4gControlColumnList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gControlColumnList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_CONTROL_COLUMN_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_CONTROL_COLUMN_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gControlColumnList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstNodeList for L4gControlColumnList {
    type Language = Language;
    type Node = L4gControlColumn;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gControlColumnList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gControlColumnList ")?;
        f.debug_list().entries(self.iter()).finish()
    }
}
impl IntoIterator for &L4gControlColumnList {
    type Item = L4gControlColumn;
    type IntoIter = AstNodeListIterator<Language, L4gControlColumn>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for L4gControlColumnList {
    type Item = L4gControlColumn;
    type IntoIter = AstNodeListIterator<Language, L4gControlColumn>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gDeclaratorList {
    syntax_list: SyntaxList,
}
impl L4gDeclaratorList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gDeclaratorList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_DECLARATOR_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_DECLARATOR_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gDeclaratorList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstSeparatedList for L4gDeclaratorList {
    type Language = Language;
    type Node = AnyL4gDeclarator;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gDeclaratorList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gDeclaratorList ")?;
        f.debug_list().entries(self.elements()).finish()
    }
}
impl IntoIterator for L4gDeclaratorList {
    type Item = SyntaxResult<AnyL4gDeclarator>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gDeclarator>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for &L4gDeclaratorList {
    type Item = SyntaxResult<AnyL4gDeclarator>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gDeclarator>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gDimensionBoundList {
    syntax_list: SyntaxList,
}
impl L4gDimensionBoundList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gDimensionBoundList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_DIMENSION_BOUND_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_DIMENSION_BOUND_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gDimensionBoundList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstSeparatedList for L4gDimensionBoundList {
    type Language = Language;
    type Node = AnyL4gDimensionBound;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gDimensionBoundList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gDimensionBoundList ")?;
        f.debug_list().entries(self.elements()).finish()
    }
}
impl IntoIterator for L4gDimensionBoundList {
    type Item = SyntaxResult<AnyL4gDimensionBound>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gDimensionBound>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for &L4gDimensionBoundList {
    type Item = SyntaxResult<AnyL4gDimensionBound>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gDimensionBound>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gDimensionList {
    syntax_list: SyntaxList,
}
impl L4gDimensionList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gDimensionList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_DIMENSION_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_DIMENSION_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gDimensionList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstNodeList for L4gDimensionList {
    type Language = Language;
    type Node = L4gDimension;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gDimensionList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gDimensionList ")?;
        f.debug_list().entries(self.iter()).finish()
    }
}
impl IntoIterator for &L4gDimensionList {
    type Item = L4gDimension;
    type IntoIter = AstNodeListIterator<Language, L4gDimension>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for L4gDimensionList {
    type Item = L4gDimension;
    type IntoIter = AstNodeListIterator<Language, L4gDimension>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gElsifClauseList {
    syntax_list: SyntaxList,
}
impl L4gElsifClauseList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gElsifClauseList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ELSIF_CLAUSE_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ELSIF_CLAUSE_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gElsifClauseList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstNodeList for L4gElsifClauseList {
    type Language = Language;
    type Node = L4gElsifClause;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gElsifClauseList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gElsifClauseList ")?;
        f.debug_list().entries(self.iter()).finish()
    }
}
impl IntoIterator for &L4gElsifClauseList {
    type Item = L4gElsifClause;
    type IntoIter = AstNodeListIterator<Language, L4gElsifClause>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for L4gElsifClauseList {
    type Item = L4gElsifClause;
    type IntoIter = AstNodeListIterator<Language, L4gElsifClause>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gExpressionList {
    syntax_list: SyntaxList,
}
impl L4gExpressionList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gExpressionList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_EXPRESSION_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_EXPRESSION_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gExpressionList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstSeparatedList for L4gExpressionList {
    type Language = Language;
    type Node = AnyL4gExpression;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gExpressionList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gExpressionList ")?;
        f.debug_list().entries(self.elements()).finish()
    }
}
impl IntoIterator for L4gExpressionList {
    type Item = SyntaxResult<AnyL4gExpression>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gExpression>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for &L4gExpressionList {
    type Item = SyntaxResult<AnyL4gExpression>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gExpression>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gFileColumnList {
    syntax_list: SyntaxList,
}
impl L4gFileColumnList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gFileColumnList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FILE_COLUMN_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FILE_COLUMN_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gFileColumnList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstSeparatedList for L4gFileColumnList {
    type Language = Language;
    type Node = AnyL4gFileColumn;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gFileColumnList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gFileColumnList ")?;
        f.debug_list().entries(self.elements()).finish()
    }
}
impl IntoIterator for L4gFileColumnList {
    type Item = SyntaxResult<AnyL4gFileColumn>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gFileColumn>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for &L4gFileColumnList {
    type Item = SyntaxResult<AnyL4gFileColumn>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gFileColumn>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gFileDeclaratorList {
    syntax_list: SyntaxList,
}
impl L4gFileDeclaratorList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gFileDeclaratorList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FILE_DECLARATOR_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FILE_DECLARATOR_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gFileDeclaratorList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstSeparatedList for L4gFileDeclaratorList {
    type Language = Language;
    type Node = AnyL4gFileDeclarator;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gFileDeclaratorList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gFileDeclaratorList ")?;
        f.debug_list().entries(self.elements()).finish()
    }
}
impl IntoIterator for L4gFileDeclaratorList {
    type Item = SyntaxResult<AnyL4gFileDeclarator>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gFileDeclarator>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for &L4gFileDeclaratorList {
    type Item = SyntaxResult<AnyL4gFileDeclarator>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gFileDeclarator>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gForColumnList {
    syntax_list: SyntaxList,
}
impl L4gForColumnList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gForColumnList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_FOR_COLUMN_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_FOR_COLUMN_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gForColumnList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstSeparatedList for L4gForColumnList {
    type Language = Language;
    type Node = AnyL4gForColumn;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gForColumnList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gForColumnList ")?;
        f.debug_list().entries(self.elements()).finish()
    }
}
impl IntoIterator for L4gForColumnList {
    type Item = SyntaxResult<AnyL4gForColumn>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gForColumn>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for &L4gForColumnList {
    type Item = SyntaxResult<AnyL4gForColumn>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gForColumn>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gKeyValueList {
    syntax_list: SyntaxList,
}
impl L4gKeyValueList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gKeyValueList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_KEY_VALUE_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_KEY_VALUE_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gKeyValueList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstSeparatedList for L4gKeyValueList {
    type Language = Language;
    type Node = AnyL4gExpression;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gKeyValueList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gKeyValueList ")?;
        f.debug_list().entries(self.elements()).finish()
    }
}
impl IntoIterator for L4gKeyValueList {
    type Item = SyntaxResult<AnyL4gExpression>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gExpression>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for &L4gKeyValueList {
    type Item = SyntaxResult<AnyL4gExpression>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gExpression>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gMaskDeclaratorList {
    syntax_list: SyntaxList,
}
impl L4gMaskDeclaratorList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gMaskDeclaratorList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_MASK_DECLARATOR_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_MASK_DECLARATOR_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gMaskDeclaratorList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstSeparatedList for L4gMaskDeclaratorList {
    type Language = Language;
    type Node = AnyL4gMaskDeclarator;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gMaskDeclaratorList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gMaskDeclaratorList ")?;
        f.debug_list().entries(self.elements()).finish()
    }
}
impl IntoIterator for L4gMaskDeclaratorList {
    type Item = SyntaxResult<AnyL4gMaskDeclarator>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gMaskDeclarator>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for &L4gMaskDeclaratorList {
    type Item = SyntaxResult<AnyL4gMaskDeclarator>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gMaskDeclarator>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gNamePartList {
    syntax_list: SyntaxList,
}
impl L4gNamePartList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gNamePartList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_NAME_PART_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_NAME_PART_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gNamePartList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstSeparatedList for L4gNamePartList {
    type Language = Language;
    type Node = AnyL4gNamePart;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gNamePartList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gNamePartList ")?;
        f.debug_list().entries(self.elements()).finish()
    }
}
impl IntoIterator for L4gNamePartList {
    type Item = SyntaxResult<AnyL4gNamePart>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gNamePart>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for &L4gNamePartList {
    type Item = SyntaxResult<AnyL4gNamePart>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gNamePart>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gOrderKeyPartList {
    syntax_list: SyntaxList,
}
impl L4gOrderKeyPartList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gOrderKeyPartList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_ORDER_KEY_PART_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_ORDER_KEY_PART_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gOrderKeyPartList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstSeparatedList for L4gOrderKeyPartList {
    type Language = Language;
    type Node = L4gOrderKeyPart;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gOrderKeyPartList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gOrderKeyPartList ")?;
        f.debug_list().entries(self.elements()).finish()
    }
}
impl IntoIterator for L4gOrderKeyPartList {
    type Item = SyntaxResult<L4gOrderKeyPart>;
    type IntoIter = AstSeparatedListNodesIterator<Language, L4gOrderKeyPart>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for &L4gOrderKeyPartList {
    type Item = SyntaxResult<L4gOrderKeyPart>;
    type IntoIter = AstSeparatedListNodesIterator<Language, L4gOrderKeyPart>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gParameterList {
    syntax_list: SyntaxList,
}
impl L4gParameterList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gParameterList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_PARAMETER_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_PARAMETER_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gParameterList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstSeparatedList for L4gParameterList {
    type Language = Language;
    type Node = AnyL4gParameter;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gParameterList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gParameterList ")?;
        f.debug_list().entries(self.elements()).finish()
    }
}
impl IntoIterator for L4gParameterList {
    type Item = SyntaxResult<AnyL4gParameter>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gParameter>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for &L4gParameterList {
    type Item = SyntaxResult<AnyL4gParameter>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gParameter>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gStatementList {
    syntax_list: SyntaxList,
}
impl L4gStatementList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gStatementList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_STATEMENT_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_STATEMENT_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gStatementList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstNodeList for L4gStatementList {
    type Language = Language;
    type Node = AnyL4gStatement;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gStatementList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gStatementList ")?;
        f.debug_list().entries(self.iter()).finish()
    }
}
impl IntoIterator for &L4gStatementList {
    type Item = AnyL4gStatement;
    type IntoIter = AstNodeListIterator<Language, AnyL4gStatement>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for L4gStatementList {
    type Item = AnyL4gStatement;
    type IntoIter = AstNodeListIterator<Language, AnyL4gStatement>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct L4gWithOperandList {
    syntax_list: SyntaxList,
}
impl L4gWithOperandList {
    #[doc = r" Create an AstNode from a SyntaxNode without checking its kind"]
    #[doc = r""]
    #[doc = r" # Safety"]
    #[doc = r" This function must be guarded with a call to [AstNode::can_cast]"]
    #[doc = r" or a match on [SyntaxNode::kind]"]
    #[inline]
    pub unsafe fn new_unchecked(syntax: SyntaxNode) -> Self {
        Self {
            syntax_list: syntax.into_list(),
        }
    }
}
impl AstNode for L4gWithOperandList {
    type Language = Language;
    const KIND_SET: SyntaxKindSet<Language> =
        SyntaxKindSet::from_raw(RawSyntaxKind(L4G_WITH_OPERAND_LIST as u16));
    fn can_cast(kind: SyntaxKind) -> bool {
        kind == L4G_WITH_OPERAND_LIST
    }
    fn cast(syntax: SyntaxNode) -> Option<Self> {
        if Self::can_cast(syntax.kind()) {
            Some(Self {
                syntax_list: syntax.into_list(),
            })
        } else {
            None
        }
    }
    fn syntax(&self) -> &SyntaxNode {
        self.syntax_list.node()
    }
    fn into_syntax(self) -> SyntaxNode {
        self.syntax_list.into_node()
    }
}
impl Serialize for L4gWithOperandList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for e in self.iter() {
            seq.serialize_element(&e)?;
        }
        seq.end()
    }
}
impl AstSeparatedList for L4gWithOperandList {
    type Language = Language;
    type Node = AnyL4gWithOperand;
    fn syntax_list(&self) -> &SyntaxList {
        &self.syntax_list
    }
    fn into_syntax_list(self) -> SyntaxList {
        self.syntax_list
    }
}
impl Debug for L4gWithOperandList {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("L4gWithOperandList ")?;
        f.debug_list().entries(self.elements()).finish()
    }
}
impl IntoIterator for L4gWithOperandList {
    type Item = SyntaxResult<AnyL4gWithOperand>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gWithOperand>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl IntoIterator for &L4gWithOperandList {
    type Item = SyntaxResult<AnyL4gWithOperand>;
    type IntoIter = AstSeparatedListNodesIterator<Language, AnyL4gWithOperand>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[derive(Clone)]
pub struct DebugSyntaxElementChildren(pub SyntaxElementChildren);
impl Debug for DebugSyntaxElementChildren {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_list()
            .entries(self.clone().0.map(DebugSyntaxElement))
            .finish()
    }
}
struct DebugSyntaxElement(SyntaxElement);
impl Debug for DebugSyntaxElement {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            SyntaxElement::Node(node) => {
                map_syntax_node ! (node . clone () , node => std :: fmt :: Debug :: fmt (& node , f))
            }
            SyntaxElement::Token(token) => Debug::fmt(token, f),
        }
    }
}
