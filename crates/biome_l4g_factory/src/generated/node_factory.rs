//! Generated file, do not edit by hand, see `xtask/codegen`

#![allow(clippy::redundant_closure)]
use biome_l4g_syntax::{
    L4gSyntaxElement as SyntaxElement, L4gSyntaxNode as SyntaxNode, L4gSyntaxToken as SyntaxToken,
    *,
};
use biome_rowan::AstNode;
pub fn l4g_alias_binding(
    l_brack_token: SyntaxToken,
    r_brack_token: SyntaxToken,
) -> L4gAliasBindingBuilder {
    L4gAliasBindingBuilder {
        l_brack_token,
        r_brack_token,
        prefix: None,
        name: None,
    }
}
pub struct L4gAliasBindingBuilder {
    l_brack_token: SyntaxToken,
    r_brack_token: SyntaxToken,
    prefix: Option<L4gClassPrefix>,
    name: Option<L4gNameBinding>,
}
impl L4gAliasBindingBuilder {
    pub fn with_prefix(mut self, prefix: L4gClassPrefix) -> Self {
        self.prefix = Some(prefix);
        self
    }
    pub fn with_name(mut self, name: L4gNameBinding) -> Self {
        self.name = Some(name);
        self
    }
    pub fn build(self) -> L4gAliasBinding {
        L4gAliasBinding::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_ALIAS_BINDING,
            [
                Some(SyntaxElement::Token(self.l_brack_token)),
                self.prefix
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.name
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                Some(SyntaxElement::Token(self.r_brack_token)),
            ],
        ))
    }
}
pub fn l4g_alias_reference(value_token: SyntaxToken) -> L4gAliasReference {
    L4gAliasReference::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_ALIAS_REFERENCE,
        [Some(SyntaxElement::Token(value_token))],
    ))
}
pub fn l4g_alloc_group_clause(
    keyword_token: SyntaxToken,
    group: AnyL4gExpression,
) -> L4gAllocGroupClause {
    L4gAllocGroupClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_ALLOC_GROUP_CLAUSE,
        [
            Some(SyntaxElement::Token(keyword_token)),
            Some(SyntaxElement::Node(group.into_syntax())),
        ],
    ))
}
pub fn l4g_arguments(
    l_paren_token: SyntaxToken,
    arguments: L4gExpressionList,
    r_paren_token: SyntaxToken,
) -> L4gArguments {
    L4gArguments::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_ARGUMENTS,
        [
            Some(SyntaxElement::Token(l_paren_token)),
            Some(SyntaxElement::Node(arguments.into_syntax())),
            Some(SyntaxElement::Token(r_paren_token)),
        ],
    ))
}
pub fn l4g_as_alias_clause(as_token: SyntaxToken, alias: L4gAliasBinding) -> L4gAsAliasClause {
    L4gAsAliasClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_AS_ALIAS_CLAUSE,
        [
            Some(SyntaxElement::Token(as_token)),
            Some(SyntaxElement::Node(alias.into_syntax())),
        ],
    ))
}
pub fn l4g_as_clause(as_token: SyntaxToken, targets: L4gExpressionList) -> L4gAsClause {
    L4gAsClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_AS_CLAUSE,
        [
            Some(SyntaxElement::Token(as_token)),
            Some(SyntaxElement::Node(targets.into_syntax())),
        ],
    ))
}
pub fn l4g_assignment_statement(
    target: AnyL4gExpression,
    operator_token: SyntaxToken,
    value: AnyL4gExpression,
) -> L4gAssignmentStatement {
    L4gAssignmentStatement::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_ASSIGNMENT_STATEMENT,
        [
            Some(SyntaxElement::Node(target.into_syntax())),
            Some(SyntaxElement::Token(operator_token)),
            Some(SyntaxElement::Node(value.into_syntax())),
        ],
    ))
}
pub fn l4g_binary_expression(
    left: AnyL4gExpression,
    operator_token: SyntaxToken,
    right: AnyL4gExpression,
) -> L4gBinaryExpression {
    L4gBinaryExpression::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_BINARY_EXPRESSION,
        [
            Some(SyntaxElement::Node(left.into_syntax())),
            Some(SyntaxElement::Token(operator_token)),
            Some(SyntaxElement::Node(right.into_syntax())),
        ],
    ))
}
pub fn l4g_call_expression(callee: AnyL4gExpression, arguments: L4gArguments) -> L4gCallExpression {
    L4gCallExpression::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_CALL_EXPRESSION,
        [
            Some(SyntaxElement::Node(callee.into_syntax())),
            Some(SyntaxElement::Node(arguments.into_syntax())),
        ],
    ))
}
pub fn l4g_call_statement(
    call_token: SyntaxToken,
    name: AnyL4gCallTarget,
) -> L4gCallStatementBuilder {
    L4gCallStatementBuilder {
        call_token,
        name,
        arguments: None,
        with: None,
        from: None,
    }
}
pub struct L4gCallStatementBuilder {
    call_token: SyntaxToken,
    name: AnyL4gCallTarget,
    arguments: Option<L4gArguments>,
    with: Option<L4gCallWithClause>,
    from: Option<L4gFromClause>,
}
impl L4gCallStatementBuilder {
    pub fn with_arguments(mut self, arguments: L4gArguments) -> Self {
        self.arguments = Some(arguments);
        self
    }
    pub fn with_with(mut self, with: L4gCallWithClause) -> Self {
        self.with = Some(with);
        self
    }
    pub fn with_from(mut self, from: L4gFromClause) -> Self {
        self.from = Some(from);
        self
    }
    pub fn build(self) -> L4gCallStatement {
        L4gCallStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_CALL_STATEMENT,
            [
                Some(SyntaxElement::Token(self.call_token)),
                Some(SyntaxElement::Node(self.name.into_syntax())),
                self.arguments
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.with
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.from
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_call_with_clause(
    with_token: SyntaxToken,
    arguments: L4gExpressionList,
) -> L4gCallWithClause {
    L4gCallWithClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_CALL_WITH_CLAUSE,
        [
            Some(SyntaxElement::Token(with_token)),
            Some(SyntaxElement::Node(arguments.into_syntax())),
        ],
    ))
}
pub fn l4g_case_statement(
    case_token: SyntaxToken,
    subject: AnyL4gExpression,
    body: L4gStatementList,
    clauses: L4gCaseClauseList,
) -> L4gCaseStatementBuilder {
    L4gCaseStatementBuilder {
        case_token,
        subject,
        body,
        clauses,
        endcase_token: None,
    }
}
pub struct L4gCaseStatementBuilder {
    case_token: SyntaxToken,
    subject: AnyL4gExpression,
    body: L4gStatementList,
    clauses: L4gCaseClauseList,
    endcase_token: Option<SyntaxToken>,
}
impl L4gCaseStatementBuilder {
    pub fn with_endcase_token(mut self, endcase_token: SyntaxToken) -> Self {
        self.endcase_token = Some(endcase_token);
        self
    }
    pub fn build(self) -> L4gCaseStatement {
        L4gCaseStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_CASE_STATEMENT,
            [
                Some(SyntaxElement::Token(self.case_token)),
                Some(SyntaxElement::Node(self.subject.into_syntax())),
                Some(SyntaxElement::Node(self.body.into_syntax())),
                Some(SyntaxElement::Node(self.clauses.into_syntax())),
                self.endcase_token.map(|token| SyntaxElement::Token(token)),
            ],
        ))
    }
}
pub fn l4g_class_prefix(value_token: SyntaxToken, colon_token: SyntaxToken) -> L4gClassPrefix {
    L4gClassPrefix::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_CLASS_PREFIX,
        [
            Some(SyntaxElement::Token(value_token)),
            Some(SyntaxElement::Token(colon_token)),
        ],
    ))
}
pub fn l4g_class_reference(
    l_brack_token: SyntaxToken,
    r_brack_token: SyntaxToken,
) -> L4gClassReferenceBuilder {
    L4gClassReferenceBuilder {
        l_brack_token,
        r_brack_token,
        prefix: None,
        alias: None,
    }
}
pub struct L4gClassReferenceBuilder {
    l_brack_token: SyntaxToken,
    r_brack_token: SyntaxToken,
    prefix: Option<L4gClassPrefix>,
    alias: Option<L4gAliasReference>,
}
impl L4gClassReferenceBuilder {
    pub fn with_prefix(mut self, prefix: L4gClassPrefix) -> Self {
        self.prefix = Some(prefix);
        self
    }
    pub fn with_alias(mut self, alias: L4gAliasReference) -> Self {
        self.alias = Some(alias);
        self
    }
    pub fn build(self) -> L4gClassReference {
        L4gClassReference::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_CLASS_REFERENCE,
            [
                Some(SyntaxElement::Token(self.l_brack_token)),
                self.prefix
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.alias
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                Some(SyntaxElement::Token(self.r_brack_token)),
            ],
        ))
    }
}
pub fn l4g_command_clause(
    keyword_token: SyntaxToken,
    operands: L4gExpressionList,
) -> L4gCommandClause {
    L4gCommandClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_COMMAND_CLAUSE,
        [
            Some(SyntaxElement::Token(keyword_token)),
            Some(SyntaxElement::Node(operands.into_syntax())),
        ],
    ))
}
pub fn l4g_command_punctuation(value_token_token: SyntaxToken) -> L4gCommandPunctuation {
    L4gCommandPunctuation::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_COMMAND_PUNCTUATION,
        [Some(SyntaxElement::Token(value_token_token))],
    ))
}
pub fn l4g_command_statement(
    verb_token: SyntaxToken,
    arguments: L4gCommandArgumentList,
) -> L4gCommandStatement {
    L4gCommandStatement::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_COMMAND_STATEMENT,
        [
            Some(SyntaxElement::Token(verb_token)),
            Some(SyntaxElement::Node(arguments.into_syntax())),
        ],
    ))
}
pub fn l4g_control_box_clause(
    word: L4gLiteralName,
    alias: L4gAliasBinding,
    source: AnyL4gExpression,
    columns: L4gControlColumnList,
) -> L4gControlBoxClause {
    L4gControlBoxClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_CONTROL_BOX_CLAUSE,
        [
            Some(SyntaxElement::Node(word.into_syntax())),
            Some(SyntaxElement::Node(alias.into_syntax())),
            Some(SyntaxElement::Node(source.into_syntax())),
            Some(SyntaxElement::Node(columns.into_syntax())),
        ],
    ))
}
pub fn l4g_control_column(value: AnyL4gExpression) -> L4gControlColumnBuilder {
    L4gControlColumnBuilder {
        value,
        using: None,
        titled: None,
        separator_token: None,
    }
}
pub struct L4gControlColumnBuilder {
    value: AnyL4gExpression,
    using: Option<L4gControlColumnUsing>,
    titled: Option<L4gControlWordClause>,
    separator_token: Option<SyntaxToken>,
}
impl L4gControlColumnBuilder {
    pub fn with_using(mut self, using: L4gControlColumnUsing) -> Self {
        self.using = Some(using);
        self
    }
    pub fn with_titled(mut self, titled: L4gControlWordClause) -> Self {
        self.titled = Some(titled);
        self
    }
    pub fn with_separator_token(mut self, separator_token: SyntaxToken) -> Self {
        self.separator_token = Some(separator_token);
        self
    }
    pub fn build(self) -> L4gControlColumn {
        L4gControlColumn::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_CONTROL_COLUMN,
            [
                Some(SyntaxElement::Node(self.value.into_syntax())),
                self.using
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.titled
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.separator_token
                    .map(|token| SyntaxElement::Token(token)),
            ],
        ))
    }
}
pub fn l4g_control_column_using(
    using_token: SyntaxToken,
    pattern: AnyL4gExpression,
) -> L4gControlColumnUsing {
    L4gControlColumnUsing::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_CONTROL_COLUMN_USING,
        [
            Some(SyntaxElement::Token(using_token)),
            Some(SyntaxElement::Node(pattern.into_syntax())),
        ],
    ))
}
pub fn l4g_control_declaration_statement(
    scope_token: SyntaxToken,
    control: L4gLiteralName,
    clauses: L4gControlClauseList,
) -> L4gControlDeclarationStatementBuilder {
    L4gControlDeclarationStatementBuilder {
        scope_token,
        control,
        clauses,
        default_token: None,
        title: None,
    }
}
pub struct L4gControlDeclarationStatementBuilder {
    scope_token: SyntaxToken,
    control: L4gLiteralName,
    clauses: L4gControlClauseList,
    default_token: Option<SyntaxToken>,
    title: Option<AnyL4gExpression>,
}
impl L4gControlDeclarationStatementBuilder {
    pub fn with_default_token(mut self, default_token: SyntaxToken) -> Self {
        self.default_token = Some(default_token);
        self
    }
    pub fn with_title(mut self, title: AnyL4gExpression) -> Self {
        self.title = Some(title);
        self
    }
    pub fn build(self) -> L4gControlDeclarationStatement {
        L4gControlDeclarationStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_CONTROL_DECLARATION_STATEMENT,
            [
                self.default_token.map(|token| SyntaxElement::Token(token)),
                Some(SyntaxElement::Token(self.scope_token)),
                Some(SyntaxElement::Node(self.control.into_syntax())),
                self.title
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                Some(SyntaxElement::Node(self.clauses.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_control_folder_clause(
    word: L4gLiteralName,
    mask: L4gControlMaskClause,
) -> L4gControlFolderClauseBuilder {
    L4gControlFolderClauseBuilder {
        word,
        mask,
        separator_token: None,
    }
}
pub struct L4gControlFolderClauseBuilder {
    word: L4gLiteralName,
    mask: L4gControlMaskClause,
    separator_token: Option<SyntaxToken>,
}
impl L4gControlFolderClauseBuilder {
    pub fn with_separator_token(mut self, separator_token: SyntaxToken) -> Self {
        self.separator_token = Some(separator_token);
        self
    }
    pub fn build(self) -> L4gControlFolderClause {
        L4gControlFolderClause::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_CONTROL_FOLDER_CLAUSE,
            [
                self.separator_token
                    .map(|token| SyntaxElement::Token(token)),
                Some(SyntaxElement::Node(self.word.into_syntax())),
                Some(SyntaxElement::Node(self.mask.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_control_mask_clause(
    mask_token: SyntaxToken,
    mask: L4gAliasBinding,
) -> L4gControlMaskClause {
    L4gControlMaskClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_CONTROL_MASK_CLAUSE,
        [
            Some(SyntaxElement::Token(mask_token)),
            Some(SyntaxElement::Node(mask.into_syntax())),
        ],
    ))
}
pub fn l4g_control_with_clause(
    with_token: SyntaxToken,
    value: AnyL4gExpression,
) -> L4gControlWithClause {
    L4gControlWithClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_CONTROL_WITH_CLAUSE,
        [
            Some(SyntaxElement::Token(with_token)),
            Some(SyntaxElement::Node(value.into_syntax())),
        ],
    ))
}
pub fn l4g_control_word_clause(
    word: L4gLiteralName,
    value: AnyL4gExpression,
) -> L4gControlWordClause {
    L4gControlWordClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_CONTROL_WORD_CLAUSE,
        [
            Some(SyntaxElement::Node(word.into_syntax())),
            Some(SyntaxElement::Node(value.into_syntax())),
        ],
    ))
}
pub fn l4g_database_key(eq_token: SyntaxToken) -> L4gDatabaseKeyBuilder {
    L4gDatabaseKeyBuilder {
        eq_token,
        name_token: None,
        value: None,
    }
}
pub struct L4gDatabaseKeyBuilder {
    eq_token: SyntaxToken,
    name_token: Option<SyntaxToken>,
    value: Option<AnyL4gExpression>,
}
impl L4gDatabaseKeyBuilder {
    pub fn with_name_token(mut self, name_token: SyntaxToken) -> Self {
        self.name_token = Some(name_token);
        self
    }
    pub fn with_value(mut self, value: AnyL4gExpression) -> Self {
        self.value = Some(value);
        self
    }
    pub fn build(self) -> L4gDatabaseKey {
        L4gDatabaseKey::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_DATABASE_KEY,
            [
                self.name_token.map(|token| SyntaxElement::Token(token)),
                Some(SyntaxElement::Token(self.eq_token)),
                self.value
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_database_statement(
    verb_token: SyntaxToken,
    targets: L4gExpressionList,
    clauses: L4gClauseList,
) -> L4gDatabaseStatementBuilder {
    L4gDatabaseStatementBuilder {
        verb_token,
        targets,
        clauses,
        mode: None,
    }
}
pub struct L4gDatabaseStatementBuilder {
    verb_token: SyntaxToken,
    targets: L4gExpressionList,
    clauses: L4gClauseList,
    mode: Option<L4gReadMode>,
}
impl L4gDatabaseStatementBuilder {
    pub fn with_mode(mut self, mode: L4gReadMode) -> Self {
        self.mode = Some(mode);
        self
    }
    pub fn build(self) -> L4gDatabaseStatement {
        L4gDatabaseStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_DATABASE_STATEMENT,
            [
                Some(SyntaxElement::Token(self.verb_token)),
                Some(SyntaxElement::Node(self.targets.into_syntax())),
                self.mode
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                Some(SyntaxElement::Node(self.clauses.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_date_literal_expression(value_token: SyntaxToken) -> L4gDateLiteralExpression {
    L4gDateLiteralExpression::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_DATE_LITERAL_EXPRESSION,
        [Some(SyntaxElement::Token(value_token))],
    ))
}
pub fn l4g_declaration_statement(
    scope_token: SyntaxToken,
    declarators: L4gDeclaratorList,
) -> L4gDeclarationStatementBuilder {
    L4gDeclarationStatementBuilder {
        scope_token,
        declarators,
        default_token: None,
        ty: None,
    }
}
pub struct L4gDeclarationStatementBuilder {
    scope_token: SyntaxToken,
    declarators: L4gDeclaratorList,
    default_token: Option<SyntaxToken>,
    ty: Option<L4gType>,
}
impl L4gDeclarationStatementBuilder {
    pub fn with_default_token(mut self, default_token: SyntaxToken) -> Self {
        self.default_token = Some(default_token);
        self
    }
    pub fn with_ty(mut self, ty: L4gType) -> Self {
        self.ty = Some(ty);
        self
    }
    pub fn build(self) -> L4gDeclarationStatement {
        L4gDeclarationStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_DECLARATION_STATEMENT,
            [
                self.default_token.map(|token| SyntaxElement::Token(token)),
                Some(SyntaxElement::Token(self.scope_token)),
                self.ty
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                Some(SyntaxElement::Node(self.declarators.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_declarator(name: L4gNameBinding, dimensions: L4gDimensionList) -> L4gDeclaratorBuilder {
    L4gDeclaratorBuilder {
        name,
        dimensions,
        size: None,
        sized: None,
        using: None,
    }
}
pub struct L4gDeclaratorBuilder {
    name: L4gNameBinding,
    dimensions: L4gDimensionList,
    size: Option<L4gSizeClause>,
    sized: Option<L4gSizedClause>,
    using: Option<AnyL4gDeclaratorUsing>,
}
impl L4gDeclaratorBuilder {
    pub fn with_size(mut self, size: L4gSizeClause) -> Self {
        self.size = Some(size);
        self
    }
    pub fn with_sized(mut self, sized: L4gSizedClause) -> Self {
        self.sized = Some(sized);
        self
    }
    pub fn with_using(mut self, using: AnyL4gDeclaratorUsing) -> Self {
        self.using = Some(using);
        self
    }
    pub fn build(self) -> L4gDeclarator {
        L4gDeclarator::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_DECLARATOR,
            [
                Some(SyntaxElement::Node(self.name.into_syntax())),
                self.size
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                Some(SyntaxElement::Node(self.dimensions.into_syntax())),
                self.sized
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.using
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_dimension(
    l_paren_token: SyntaxToken,
    bounds: L4gDimensionBoundList,
    r_paren_token: SyntaxToken,
) -> L4gDimension {
    L4gDimension::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_DIMENSION,
        [
            Some(SyntaxElement::Token(l_paren_token)),
            Some(SyntaxElement::Node(bounds.into_syntax())),
            Some(SyntaxElement::Token(r_paren_token)),
        ],
    ))
}
pub fn l4g_dynamic_call_target(
    eq_token: SyntaxToken,
    value: AnyL4gExpression,
) -> L4gDynamicCallTarget {
    L4gDynamicCallTarget::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_DYNAMIC_CALL_TARGET,
        [
            Some(SyntaxElement::Token(eq_token)),
            Some(SyntaxElement::Node(value.into_syntax())),
        ],
    ))
}
pub fn l4g_dynamic_file_name(eq_token: SyntaxToken, value: AnyL4gExpression) -> L4gDynamicFileName {
    L4gDynamicFileName::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_DYNAMIC_FILE_NAME,
        [
            Some(SyntaxElement::Token(eq_token)),
            Some(SyntaxElement::Node(value.into_syntax())),
        ],
    ))
}
pub fn l4g_dynamic_func_expression(
    keyword_token: SyntaxToken,
    eq_token: SyntaxToken,
    target: AnyL4gExpression,
) -> L4gDynamicFuncExpressionBuilder {
    L4gDynamicFuncExpressionBuilder {
        keyword_token,
        eq_token,
        target,
        with_token: None,
        arguments: None,
    }
}
pub struct L4gDynamicFuncExpressionBuilder {
    keyword_token: SyntaxToken,
    eq_token: SyntaxToken,
    target: AnyL4gExpression,
    with_token: Option<SyntaxToken>,
    arguments: Option<L4gArguments>,
}
impl L4gDynamicFuncExpressionBuilder {
    pub fn with_with_token(mut self, with_token: SyntaxToken) -> Self {
        self.with_token = Some(with_token);
        self
    }
    pub fn with_arguments(mut self, arguments: L4gArguments) -> Self {
        self.arguments = Some(arguments);
        self
    }
    pub fn build(self) -> L4gDynamicFuncExpression {
        L4gDynamicFuncExpression::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_DYNAMIC_FUNC_EXPRESSION,
            [
                Some(SyntaxElement::Token(self.keyword_token)),
                Some(SyntaxElement::Token(self.eq_token)),
                Some(SyntaxElement::Node(self.target.into_syntax())),
                self.with_token.map(|token| SyntaxElement::Token(token)),
                self.arguments
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_dynamic_using_clause(
    using_token: SyntaxToken,
    eq_token: SyntaxToken,
    value: AnyL4gExpression,
) -> L4gDynamicUsingClause {
    L4gDynamicUsingClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_DYNAMIC_USING_CLAUSE,
        [
            Some(SyntaxElement::Token(using_token)),
            Some(SyntaxElement::Token(eq_token)),
            Some(SyntaxElement::Node(value.into_syntax())),
        ],
    ))
}
pub fn l4g_else_clause(else_token: SyntaxToken, body: L4gStatementList) -> L4gElseClause {
    L4gElseClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_ELSE_CLAUSE,
        [
            Some(SyntaxElement::Token(else_token)),
            Some(SyntaxElement::Node(body.into_syntax())),
        ],
    ))
}
pub fn l4g_elsif_clause(
    elsif_token: SyntaxToken,
    condition: AnyL4gExpression,
    body: L4gStatementList,
) -> L4gElsifClauseBuilder {
    L4gElsifClauseBuilder {
        elsif_token,
        condition,
        body,
        then_token: None,
    }
}
pub struct L4gElsifClauseBuilder {
    elsif_token: SyntaxToken,
    condition: AnyL4gExpression,
    body: L4gStatementList,
    then_token: Option<SyntaxToken>,
}
impl L4gElsifClauseBuilder {
    pub fn with_then_token(mut self, then_token: SyntaxToken) -> Self {
        self.then_token = Some(then_token);
        self
    }
    pub fn build(self) -> L4gElsifClause {
        L4gElsifClause::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_ELSIF_CLAUSE,
            [
                Some(SyntaxElement::Token(self.elsif_token)),
                Some(SyntaxElement::Node(self.condition.into_syntax())),
                self.then_token.map(|token| SyntaxElement::Token(token)),
                Some(SyntaxElement::Node(self.body.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_end_statement(end_token: SyntaxToken) -> L4gEndStatementBuilder {
    L4gEndStatementBuilder {
        end_token,
        value: None,
    }
}
pub struct L4gEndStatementBuilder {
    end_token: SyntaxToken,
    value: Option<AnyL4gExpression>,
}
impl L4gEndStatementBuilder {
    pub fn with_value(mut self, value: AnyL4gExpression) -> Self {
        self.value = Some(value);
        self
    }
    pub fn build(self) -> L4gEndStatement {
        L4gEndStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_END_STATEMENT,
            [
                Some(SyntaxElement::Token(self.end_token)),
                self.value
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_expression_statement(expression: AnyL4gExpression) -> L4gExpressionStatement {
    L4gExpressionStatement::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_EXPRESSION_STATEMENT,
        [Some(SyntaxElement::Node(expression.into_syntax()))],
    ))
}
pub fn l4g_field_reference(class: L4gClassReference, field: L4gLiteralName) -> L4gFieldReference {
    L4gFieldReference::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_FIELD_REFERENCE,
        [
            Some(SyntaxElement::Node(class.into_syntax())),
            Some(SyntaxElement::Node(field.into_syntax())),
        ],
    ))
}
pub fn l4g_file_column(ty: L4gType, declarator: L4gDeclarator) -> L4gFileColumn {
    L4gFileColumn::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_FILE_COLUMN,
        [
            Some(SyntaxElement::Node(ty.into_syntax())),
            Some(SyntaxElement::Node(declarator.into_syntax())),
        ],
    ))
}
pub fn l4g_file_columns_declaration_statement(
    scope_token: SyntaxToken,
    file_token: SyntaxToken,
    l_paren_token: SyntaxToken,
    columns: L4gFileColumnList,
    r_paren_token: SyntaxToken,
) -> L4gFileColumnsDeclarationStatementBuilder {
    L4gFileColumnsDeclarationStatementBuilder {
        scope_token,
        file_token,
        l_paren_token,
        columns,
        r_paren_token,
        source: None,
        alias: None,
    }
}
pub struct L4gFileColumnsDeclarationStatementBuilder {
    scope_token: SyntaxToken,
    file_token: SyntaxToken,
    l_paren_token: SyntaxToken,
    columns: L4gFileColumnList,
    r_paren_token: SyntaxToken,
    source: Option<AnyL4gFileSource>,
    alias: Option<L4gAsAliasClause>,
}
impl L4gFileColumnsDeclarationStatementBuilder {
    pub fn with_source(mut self, source: AnyL4gFileSource) -> Self {
        self.source = Some(source);
        self
    }
    pub fn with_alias(mut self, alias: L4gAsAliasClause) -> Self {
        self.alias = Some(alias);
        self
    }
    pub fn build(self) -> L4gFileColumnsDeclarationStatement {
        L4gFileColumnsDeclarationStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_FILE_COLUMNS_DECLARATION_STATEMENT,
            [
                Some(SyntaxElement::Token(self.scope_token)),
                Some(SyntaxElement::Token(self.file_token)),
                Some(SyntaxElement::Token(self.l_paren_token)),
                Some(SyntaxElement::Node(self.columns.into_syntax())),
                Some(SyntaxElement::Token(self.r_paren_token)),
                self.source
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.alias
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_file_declaration_statement(
    scope_token: SyntaxToken,
    file_token: SyntaxToken,
    declarators: L4gFileDeclaratorList,
    clauses: L4gClauseList,
) -> L4gFileDeclarationStatement {
    L4gFileDeclarationStatement::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_FILE_DECLARATION_STATEMENT,
        [
            Some(SyntaxElement::Token(scope_token)),
            Some(SyntaxElement::Token(file_token)),
            Some(SyntaxElement::Node(declarators.into_syntax())),
            Some(SyntaxElement::Node(clauses.into_syntax())),
        ],
    ))
}
pub fn l4g_file_declarator() -> L4gFileDeclaratorBuilder {
    L4gFileDeclaratorBuilder {
        name: None,
        alias: None,
    }
}
pub struct L4gFileDeclaratorBuilder {
    name: Option<AnyL4gFileName>,
    alias: Option<L4gAliasBinding>,
}
impl L4gFileDeclaratorBuilder {
    pub fn with_name(mut self, name: AnyL4gFileName) -> Self {
        self.name = Some(name);
        self
    }
    pub fn with_alias(mut self, alias: L4gAliasBinding) -> Self {
        self.alias = Some(alias);
        self
    }
    pub fn build(self) -> L4gFileDeclarator {
        L4gFileDeclarator::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_FILE_DECLARATOR,
            [
                self.name
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.alias
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_file_name_column(name: L4gNameBinding) -> L4gFileNameColumn {
    L4gFileNameColumn::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_FILE_NAME_COLUMN,
        [Some(SyntaxElement::Node(name.into_syntax()))],
    ))
}
pub fn l4g_file_source_clause(
    from_token: SyntaxToken,
    variable_token: SyntaxToken,
    variables: L4gExpressionList,
) -> L4gFileSourceClause {
    L4gFileSourceClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_FILE_SOURCE_CLAUSE,
        [
            Some(SyntaxElement::Token(from_token)),
            Some(SyntaxElement::Token(variable_token)),
            Some(SyntaxElement::Node(variables.into_syntax())),
        ],
    ))
}
pub fn l4g_file_system_source_clause(
    from_token: SyntaxToken,
    system: L4gLiteralName,
    command: AnyL4gExpression,
) -> L4gFileSystemSourceClause {
    L4gFileSystemSourceClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_FILE_SYSTEM_SOURCE_CLAUSE,
        [
            Some(SyntaxElement::Token(from_token)),
            Some(SyntaxElement::Node(system.into_syntax())),
            Some(SyntaxElement::Node(command.into_syntax())),
        ],
    ))
}
pub fn l4g_for_column(ty: L4gType, declarator: L4gDeclarator) -> L4gForColumn {
    L4gForColumn::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_FOR_COLUMN,
        [
            Some(SyntaxElement::Node(ty.into_syntax())),
            Some(SyntaxElement::Node(declarator.into_syntax())),
        ],
    ))
}
pub fn l4g_for_columns(
    l_paren_token: SyntaxToken,
    columns: L4gForColumnList,
    r_paren_token: SyntaxToken,
) -> L4gForColumns {
    L4gForColumns::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_FOR_COLUMNS,
        [
            Some(SyntaxElement::Token(l_paren_token)),
            Some(SyntaxElement::Node(columns.into_syntax())),
            Some(SyntaxElement::Token(r_paren_token)),
        ],
    ))
}
pub fn l4g_for_index_header(
    variable: AnyL4gExpression,
    eq_token: SyntaxToken,
    start: AnyL4gExpression,
) -> L4gForIndexHeaderBuilder {
    L4gForIndexHeaderBuilder {
        variable,
        eq_token,
        start,
        to: None,
        step: None,
    }
}
pub struct L4gForIndexHeaderBuilder {
    variable: AnyL4gExpression,
    eq_token: SyntaxToken,
    start: AnyL4gExpression,
    to: Option<L4gToClause>,
    step: Option<L4gStepClause>,
}
impl L4gForIndexHeaderBuilder {
    pub fn with_to(mut self, to: L4gToClause) -> Self {
        self.to = Some(to);
        self
    }
    pub fn with_step(mut self, step: L4gStepClause) -> Self {
        self.step = Some(step);
        self
    }
    pub fn build(self) -> L4gForIndexHeader {
        L4gForIndexHeader::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_FOR_INDEX_HEADER,
            [
                Some(SyntaxElement::Node(self.variable.into_syntax())),
                Some(SyntaxElement::Token(self.eq_token)),
                Some(SyntaxElement::Node(self.start.into_syntax())),
                self.to
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.step
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_for_key_header(clauses: L4gClauseList) -> L4gForKeyHeaderBuilder {
    L4gForKeyHeaderBuilder {
        clauses,
        key: None,
        mode: None,
    }
}
pub struct L4gForKeyHeaderBuilder {
    clauses: L4gClauseList,
    key: Option<AnyL4gExpression>,
    mode: Option<L4gReadMode>,
}
impl L4gForKeyHeaderBuilder {
    pub fn with_key(mut self, key: AnyL4gExpression) -> Self {
        self.key = Some(key);
        self
    }
    pub fn with_mode(mut self, mode: L4gReadMode) -> Self {
        self.mode = Some(mode);
        self
    }
    pub fn build(self) -> L4gForKeyHeader {
        L4gForKeyHeader::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_FOR_KEY_HEADER,
            [
                self.key
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.mode
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                Some(SyntaxElement::Node(self.clauses.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_for_list_header(
    variable: AnyL4gExpression,
    eq_token: SyntaxToken,
    values: L4gExpressionList,
) -> L4gForListHeader {
    L4gForListHeader::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_FOR_LIST_HEADER,
        [
            Some(SyntaxElement::Node(variable.into_syntax())),
            Some(SyntaxElement::Token(eq_token)),
            Some(SyntaxElement::Node(values.into_syntax())),
        ],
    ))
}
pub fn l4g_for_sql_header(columns: L4gForColumns, clauses: L4gClauseList) -> L4gForSqlHeader {
    L4gForSqlHeader::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_FOR_SQL_HEADER,
        [
            Some(SyntaxElement::Node(columns.into_syntax())),
            Some(SyntaxElement::Node(clauses.into_syntax())),
        ],
    ))
}
pub fn l4g_for_statement(
    for_token: SyntaxToken,
    header: AnyL4gForHeader,
    body: L4gStatementList,
) -> L4gForStatementBuilder {
    L4gForStatementBuilder {
        for_token,
        header,
        body,
        next_clause: None,
    }
}
pub struct L4gForStatementBuilder {
    for_token: SyntaxToken,
    header: AnyL4gForHeader,
    body: L4gStatementList,
    next_clause: Option<L4gNextClause>,
}
impl L4gForStatementBuilder {
    pub fn with_next_clause(mut self, next_clause: L4gNextClause) -> Self {
        self.next_clause = Some(next_clause);
        self
    }
    pub fn build(self) -> L4gForStatement {
        L4gForStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_FOR_STATEMENT,
            [
                Some(SyntaxElement::Token(self.for_token)),
                Some(SyntaxElement::Node(self.header.into_syntax())),
                Some(SyntaxElement::Node(self.body.into_syntax())),
                self.next_clause
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_from_clause(from_token: SyntaxToken, value: AnyL4gExpression) -> L4gFromClauseBuilder {
    L4gFromClauseBuilder {
        from_token,
        value,
        eq_token: None,
    }
}
pub struct L4gFromClauseBuilder {
    from_token: SyntaxToken,
    value: AnyL4gExpression,
    eq_token: Option<SyntaxToken>,
}
impl L4gFromClauseBuilder {
    pub fn with_eq_token(mut self, eq_token: SyntaxToken) -> Self {
        self.eq_token = Some(eq_token);
        self
    }
    pub fn build(self) -> L4gFromClause {
        L4gFromClause::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_FROM_CLAUSE,
            [
                Some(SyntaxElement::Token(self.from_token)),
                self.eq_token.map(|token| SyntaxElement::Token(token)),
                Some(SyntaxElement::Node(self.value.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_func_expression(
    keyword_token: SyntaxToken,
    name: L4gQualifiedName,
) -> L4gFuncExpressionBuilder {
    L4gFuncExpressionBuilder {
        keyword_token,
        name,
        arguments: None,
    }
}
pub struct L4gFuncExpressionBuilder {
    keyword_token: SyntaxToken,
    name: L4gQualifiedName,
    arguments: Option<L4gArguments>,
}
impl L4gFuncExpressionBuilder {
    pub fn with_arguments(mut self, arguments: L4gArguments) -> Self {
        self.arguments = Some(arguments);
        self
    }
    pub fn build(self) -> L4gFuncExpression {
        L4gFuncExpression::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_FUNC_EXPRESSION,
            [
                Some(SyntaxElement::Token(self.keyword_token)),
                Some(SyntaxElement::Node(self.name.into_syntax())),
                self.arguments
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_gosub_statement(
    gosub_token: SyntaxToken,
    label: L4gLabelReference,
) -> L4gGosubStatementBuilder {
    L4gGosubStatementBuilder {
        gosub_token,
        label,
        from: None,
    }
}
pub struct L4gGosubStatementBuilder {
    gosub_token: SyntaxToken,
    label: L4gLabelReference,
    from: Option<L4gFromClause>,
}
impl L4gGosubStatementBuilder {
    pub fn with_from(mut self, from: L4gFromClause) -> Self {
        self.from = Some(from);
        self
    }
    pub fn build(self) -> L4gGosubStatement {
        L4gGosubStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_GOSUB_STATEMENT,
            [
                Some(SyntaxElement::Token(self.gosub_token)),
                Some(SyntaxElement::Node(self.label.into_syntax())),
                self.from
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_goto_statement(
    goto_token: SyntaxToken,
    label: L4gLabelReference,
) -> L4gGotoStatementBuilder {
    L4gGotoStatementBuilder {
        goto_token,
        label,
        from: None,
    }
}
pub struct L4gGotoStatementBuilder {
    goto_token: SyntaxToken,
    label: L4gLabelReference,
    from: Option<L4gFromClause>,
}
impl L4gGotoStatementBuilder {
    pub fn with_from(mut self, from: L4gFromClause) -> Self {
        self.from = Some(from);
        self
    }
    pub fn build(self) -> L4gGotoStatement {
        L4gGotoStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_GOTO_STATEMENT,
            [
                Some(SyntaxElement::Token(self.goto_token)),
                Some(SyntaxElement::Node(self.label.into_syntax())),
                self.from
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_handler_title(titled_token: SyntaxToken, value: AnyL4gExpression) -> L4gHandlerTitle {
    L4gHandlerTitle::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_HANDLER_TITLE,
        [
            Some(SyntaxElement::Token(titled_token)),
            Some(SyntaxElement::Node(value.into_syntax())),
        ],
    ))
}
pub fn l4g_if_statement(
    if_token: SyntaxToken,
    condition: AnyL4gExpression,
    body: L4gStatementList,
    elsif_clauses: L4gElsifClauseList,
) -> L4gIfStatementBuilder {
    L4gIfStatementBuilder {
        if_token,
        condition,
        body,
        elsif_clauses,
        then_token: None,
        else_clause: None,
        endif_token: None,
    }
}
pub struct L4gIfStatementBuilder {
    if_token: SyntaxToken,
    condition: AnyL4gExpression,
    body: L4gStatementList,
    elsif_clauses: L4gElsifClauseList,
    then_token: Option<SyntaxToken>,
    else_clause: Option<L4gElseClause>,
    endif_token: Option<SyntaxToken>,
}
impl L4gIfStatementBuilder {
    pub fn with_then_token(mut self, then_token: SyntaxToken) -> Self {
        self.then_token = Some(then_token);
        self
    }
    pub fn with_else_clause(mut self, else_clause: L4gElseClause) -> Self {
        self.else_clause = Some(else_clause);
        self
    }
    pub fn with_endif_token(mut self, endif_token: SyntaxToken) -> Self {
        self.endif_token = Some(endif_token);
        self
    }
    pub fn build(self) -> L4gIfStatement {
        L4gIfStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_IF_STATEMENT,
            [
                Some(SyntaxElement::Token(self.if_token)),
                Some(SyntaxElement::Node(self.condition.into_syntax())),
                self.then_token.map(|token| SyntaxElement::Token(token)),
                Some(SyntaxElement::Node(self.body.into_syntax())),
                Some(SyntaxElement::Node(self.elsif_clauses.into_syntax())),
                self.else_clause
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.endif_token.map(|token| SyntaxElement::Token(token)),
            ],
        ))
    }
}
pub fn l4g_java_bridge_call_expression(
    keyword_token: SyntaxToken,
    eq_token: SyntaxToken,
    target: AnyL4gExpression,
) -> L4gJavaBridgeCallExpressionBuilder {
    L4gJavaBridgeCallExpressionBuilder {
        keyword_token,
        eq_token,
        target,
        using: None,
        with_token: None,
        arguments: None,
    }
}
pub struct L4gJavaBridgeCallExpressionBuilder {
    keyword_token: SyntaxToken,
    eq_token: SyntaxToken,
    target: AnyL4gExpression,
    using: Option<L4gUsingClause>,
    with_token: Option<SyntaxToken>,
    arguments: Option<L4gArguments>,
}
impl L4gJavaBridgeCallExpressionBuilder {
    pub fn with_using(mut self, using: L4gUsingClause) -> Self {
        self.using = Some(using);
        self
    }
    pub fn with_with_token(mut self, with_token: SyntaxToken) -> Self {
        self.with_token = Some(with_token);
        self
    }
    pub fn with_arguments(mut self, arguments: L4gArguments) -> Self {
        self.arguments = Some(arguments);
        self
    }
    pub fn build(self) -> L4gJavaBridgeCallExpression {
        L4gJavaBridgeCallExpression::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_JAVA_BRIDGE_CALL_EXPRESSION,
            [
                Some(SyntaxElement::Token(self.keyword_token)),
                Some(SyntaxElement::Token(self.eq_token)),
                Some(SyntaxElement::Node(self.target.into_syntax())),
                self.using
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.with_token.map(|token| SyntaxElement::Token(token)),
                self.arguments
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_key_value_expression(items: L4gKeyValueList) -> L4gKeyValueExpression {
    L4gKeyValueExpression::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_KEY_VALUE_EXPRESSION,
        [Some(SyntaxElement::Node(items.into_syntax()))],
    ))
}
pub fn l4g_label_binding(value_token_token: SyntaxToken) -> L4gLabelBinding {
    L4gLabelBinding::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_LABEL_BINDING,
        [Some(SyntaxElement::Token(value_token_token))],
    ))
}
pub fn l4g_label_block(label: L4gLabelStatement, body: L4gStatementList) -> L4gLabelBlock {
    L4gLabelBlock::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_LABEL_BLOCK,
        [
            Some(SyntaxElement::Node(label.into_syntax())),
            Some(SyntaxElement::Node(body.into_syntax())),
        ],
    ))
}
pub fn l4g_label_reference(value_token_token: SyntaxToken) -> L4gLabelReference {
    L4gLabelReference::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_LABEL_REFERENCE,
        [Some(SyntaxElement::Token(value_token_token))],
    ))
}
pub fn l4g_label_statement(label: L4gLabelBinding) -> L4gLabelStatement {
    L4gLabelStatement::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_LABEL_STATEMENT,
        [Some(SyntaxElement::Node(label.into_syntax()))],
    ))
}
pub fn l4g_legacy_alloc_group(
    eq_token: SyntaxToken,
    group: AnyL4gExpression,
    comma_token: SyntaxToken,
) -> L4gLegacyAllocGroup {
    L4gLegacyAllocGroup::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_LEGACY_ALLOC_GROUP,
        [
            Some(SyntaxElement::Token(eq_token)),
            Some(SyntaxElement::Node(group.into_syntax())),
            Some(SyntaxElement::Token(comma_token)),
        ],
    ))
}
pub fn l4g_literal_name(value_token: SyntaxToken) -> L4gLiteralName {
    L4gLiteralName::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_LITERAL_NAME,
        [Some(SyntaxElement::Token(value_token))],
    ))
}
pub fn l4g_lock_statement(
    verb_token: SyntaxToken,
    targets: L4gExpressionList,
    clauses: L4gClauseList,
) -> L4gLockStatementBuilder {
    L4gLockStatementBuilder {
        verb_token,
        targets,
        clauses,
        eq_token: None,
        value: None,
    }
}
pub struct L4gLockStatementBuilder {
    verb_token: SyntaxToken,
    targets: L4gExpressionList,
    clauses: L4gClauseList,
    eq_token: Option<SyntaxToken>,
    value: Option<AnyL4gExpression>,
}
impl L4gLockStatementBuilder {
    pub fn with_eq_token(mut self, eq_token: SyntaxToken) -> Self {
        self.eq_token = Some(eq_token);
        self
    }
    pub fn with_value(mut self, value: AnyL4gExpression) -> Self {
        self.value = Some(value);
        self
    }
    pub fn build(self) -> L4gLockStatement {
        L4gLockStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_LOCK_STATEMENT,
            [
                Some(SyntaxElement::Token(self.verb_token)),
                Some(SyntaxElement::Node(self.targets.into_syntax())),
                self.eq_token.map(|token| SyntaxElement::Token(token)),
                self.value
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                Some(SyntaxElement::Node(self.clauses.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_mask_declaration_statement(
    mask_token: SyntaxToken,
    declarators: L4gMaskDeclaratorList,
) -> L4gMaskDeclarationStatementBuilder {
    L4gMaskDeclarationStatementBuilder {
        mask_token,
        declarators,
        scope_token: None,
    }
}
pub struct L4gMaskDeclarationStatementBuilder {
    mask_token: SyntaxToken,
    declarators: L4gMaskDeclaratorList,
    scope_token: Option<SyntaxToken>,
}
impl L4gMaskDeclarationStatementBuilder {
    pub fn with_scope_token(mut self, scope_token: SyntaxToken) -> Self {
        self.scope_token = Some(scope_token);
        self
    }
    pub fn build(self) -> L4gMaskDeclarationStatement {
        L4gMaskDeclarationStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_MASK_DECLARATION_STATEMENT,
            [
                self.scope_token.map(|token| SyntaxElement::Token(token)),
                Some(SyntaxElement::Token(self.mask_token)),
                Some(SyntaxElement::Node(self.declarators.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_mask_declarator() -> L4gMaskDeclaratorBuilder {
    L4gMaskDeclaratorBuilder {
        eq_token: None,
        name: None,
        alias: None,
    }
}
pub struct L4gMaskDeclaratorBuilder {
    eq_token: Option<SyntaxToken>,
    name: Option<AnyL4gExpression>,
    alias: Option<L4gAliasBinding>,
}
impl L4gMaskDeclaratorBuilder {
    pub fn with_eq_token(mut self, eq_token: SyntaxToken) -> Self {
        self.eq_token = Some(eq_token);
        self
    }
    pub fn with_name(mut self, name: AnyL4gExpression) -> Self {
        self.name = Some(name);
        self
    }
    pub fn with_alias(mut self, alias: L4gAliasBinding) -> Self {
        self.alias = Some(alias);
        self
    }
    pub fn build(self) -> L4gMaskDeclarator {
        L4gMaskDeclarator::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_MASK_DECLARATOR,
            [
                self.eq_token.map(|token| SyntaxElement::Token(token)),
                self.name
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.alias
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_member_expression(
    object: AnyL4gExpression,
    dot_token: SyntaxToken,
    member: L4gLiteralName,
) -> L4gMemberExpression {
    L4gMemberExpression::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_MEMBER_EXPRESSION,
        [
            Some(SyntaxElement::Node(object.into_syntax())),
            Some(SyntaxElement::Token(dot_token)),
            Some(SyntaxElement::Node(member.into_syntax())),
        ],
    ))
}
pub fn l4g_name_binding(value_token: SyntaxToken) -> L4gNameBinding {
    L4gNameBinding::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_NAME_BINDING,
        [Some(SyntaxElement::Token(value_token))],
    ))
}
pub fn l4g_name_reference(value_token: SyntaxToken) -> L4gNameReference {
    L4gNameReference::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_NAME_REFERENCE,
        [Some(SyntaxElement::Token(value_token))],
    ))
}
pub fn l4g_new_instance_expression(
    keyword_token: SyntaxToken,
    class: AnyL4gExpression,
) -> L4gNewInstanceExpressionBuilder {
    L4gNewInstanceExpressionBuilder {
        keyword_token,
        class,
        legacy_group: None,
        arguments: None,
        alloc_group: None,
    }
}
pub struct L4gNewInstanceExpressionBuilder {
    keyword_token: SyntaxToken,
    class: AnyL4gExpression,
    legacy_group: Option<L4gLegacyAllocGroup>,
    arguments: Option<L4gArguments>,
    alloc_group: Option<L4gAllocGroupClause>,
}
impl L4gNewInstanceExpressionBuilder {
    pub fn with_legacy_group(mut self, legacy_group: L4gLegacyAllocGroup) -> Self {
        self.legacy_group = Some(legacy_group);
        self
    }
    pub fn with_arguments(mut self, arguments: L4gArguments) -> Self {
        self.arguments = Some(arguments);
        self
    }
    pub fn with_alloc_group(mut self, alloc_group: L4gAllocGroupClause) -> Self {
        self.alloc_group = Some(alloc_group);
        self
    }
    pub fn build(self) -> L4gNewInstanceExpression {
        L4gNewInstanceExpression::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_NEW_INSTANCE_EXPRESSION,
            [
                Some(SyntaxElement::Token(self.keyword_token)),
                self.legacy_group
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                Some(SyntaxElement::Node(self.class.into_syntax())),
                self.arguments
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.alloc_group
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_next_clause(next_token: SyntaxToken) -> L4gNextClauseBuilder {
    L4gNextClauseBuilder {
        next_token,
        target: None,
    }
}
pub struct L4gNextClauseBuilder {
    next_token: SyntaxToken,
    target: Option<AnyL4gExpression>,
}
impl L4gNextClauseBuilder {
    pub fn with_target(mut self, target: AnyL4gExpression) -> Self {
        self.target = Some(target);
        self
    }
    pub fn build(self) -> L4gNextClause {
        L4gNextClause::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_NEXT_CLAUSE,
            [
                Some(SyntaxElement::Token(self.next_token)),
                self.target
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_number_literal_expression(value_token: SyntaxToken) -> L4gNumberLiteralExpression {
    L4gNumberLiteralExpression::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_NUMBER_LITERAL_EXPRESSION,
        [Some(SyntaxElement::Token(value_token))],
    ))
}
pub fn l4g_omitted_bound() -> L4gOmittedBound {
    L4gOmittedBound::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_OMITTED_BOUND,
        [],
    ))
}
pub fn l4g_on_error_statement(keyword_token: SyntaxToken) -> L4gOnErrorStatementBuilder {
    L4gOnErrorStatementBuilder {
        keyword_token,
        target: None,
        from: None,
    }
}
pub struct L4gOnErrorStatementBuilder {
    keyword_token: SyntaxToken,
    target: Option<L4gLabelReference>,
    from: Option<L4gFromClause>,
}
impl L4gOnErrorStatementBuilder {
    pub fn with_target(mut self, target: L4gLabelReference) -> Self {
        self.target = Some(target);
        self
    }
    pub fn with_from(mut self, from: L4gFromClause) -> Self {
        self.from = Some(from);
        self
    }
    pub fn build(self) -> L4gOnErrorStatement {
        L4gOnErrorStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_ON_ERROR_STATEMENT,
            [
                Some(SyntaxElement::Token(self.keyword_token)),
                self.target
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.from
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_on_event_call_statement(
    verb_token: SyntaxToken,
    event: AnyL4gExpression,
    call_token: SyntaxToken,
    name: L4gNameReference,
) -> L4gOnEventCallStatementBuilder {
    L4gOnEventCallStatementBuilder {
        verb_token,
        event,
        call_token,
        name,
        scope_token: None,
        title: None,
        arguments: None,
        from: None,
    }
}
pub struct L4gOnEventCallStatementBuilder {
    verb_token: SyntaxToken,
    event: AnyL4gExpression,
    call_token: SyntaxToken,
    name: L4gNameReference,
    scope_token: Option<SyntaxToken>,
    title: Option<L4gHandlerTitle>,
    arguments: Option<L4gArguments>,
    from: Option<L4gFromClause>,
}
impl L4gOnEventCallStatementBuilder {
    pub fn with_scope_token(mut self, scope_token: SyntaxToken) -> Self {
        self.scope_token = Some(scope_token);
        self
    }
    pub fn with_title(mut self, title: L4gHandlerTitle) -> Self {
        self.title = Some(title);
        self
    }
    pub fn with_arguments(mut self, arguments: L4gArguments) -> Self {
        self.arguments = Some(arguments);
        self
    }
    pub fn with_from(mut self, from: L4gFromClause) -> Self {
        self.from = Some(from);
        self
    }
    pub fn build(self) -> L4gOnEventCallStatement {
        L4gOnEventCallStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_ON_EVENT_CALL_STATEMENT,
            [
                self.scope_token.map(|token| SyntaxElement::Token(token)),
                Some(SyntaxElement::Token(self.verb_token)),
                Some(SyntaxElement::Node(self.event.into_syntax())),
                self.title
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                Some(SyntaxElement::Token(self.call_token)),
                Some(SyntaxElement::Node(self.name.into_syntax())),
                self.arguments
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.from
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_on_event_gosub_statement(
    verb_token: SyntaxToken,
    event: AnyL4gExpression,
    gosub_token: SyntaxToken,
    label: L4gLabelReference,
) -> L4gOnEventGosubStatementBuilder {
    L4gOnEventGosubStatementBuilder {
        verb_token,
        event,
        gosub_token,
        label,
        scope_token: None,
        title: None,
        from: None,
    }
}
pub struct L4gOnEventGosubStatementBuilder {
    verb_token: SyntaxToken,
    event: AnyL4gExpression,
    gosub_token: SyntaxToken,
    label: L4gLabelReference,
    scope_token: Option<SyntaxToken>,
    title: Option<L4gHandlerTitle>,
    from: Option<L4gFromClause>,
}
impl L4gOnEventGosubStatementBuilder {
    pub fn with_scope_token(mut self, scope_token: SyntaxToken) -> Self {
        self.scope_token = Some(scope_token);
        self
    }
    pub fn with_title(mut self, title: L4gHandlerTitle) -> Self {
        self.title = Some(title);
        self
    }
    pub fn with_from(mut self, from: L4gFromClause) -> Self {
        self.from = Some(from);
        self
    }
    pub fn build(self) -> L4gOnEventGosubStatement {
        L4gOnEventGosubStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_ON_EVENT_GOSUB_STATEMENT,
            [
                self.scope_token.map(|token| SyntaxElement::Token(token)),
                Some(SyntaxElement::Token(self.verb_token)),
                Some(SyntaxElement::Node(self.event.into_syntax())),
                self.title
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                Some(SyntaxElement::Token(self.gosub_token)),
                Some(SyntaxElement::Node(self.label.into_syntax())),
                self.from
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_order_by_clause(
    order_token: SyntaxToken,
    by_token: SyntaxToken,
    keys: L4gExpressionList,
) -> L4gOrderByClauseBuilder {
    L4gOrderByClauseBuilder {
        order_token,
        by_token,
        keys,
        direction_token: None,
    }
}
pub struct L4gOrderByClauseBuilder {
    order_token: SyntaxToken,
    by_token: SyntaxToken,
    keys: L4gExpressionList,
    direction_token: Option<SyntaxToken>,
}
impl L4gOrderByClauseBuilder {
    pub fn with_direction_token(mut self, direction_token: SyntaxToken) -> Self {
        self.direction_token = Some(direction_token);
        self
    }
    pub fn build(self) -> L4gOrderByClause {
        L4gOrderByClause::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_ORDER_BY_CLAUSE,
            [
                Some(SyntaxElement::Token(self.order_token)),
                Some(SyntaxElement::Token(self.by_token)),
                Some(SyntaxElement::Node(self.keys.into_syntax())),
                self.direction_token
                    .map(|token| SyntaxElement::Token(token)),
            ],
        ))
    }
}
pub fn l4g_order_by_key_clause(
    order_token: SyntaxToken,
    by_token: SyntaxToken,
    key_word_token: SyntaxToken,
    name_token: SyntaxToken,
    parts: L4gOrderKeyPartList,
) -> L4gOrderByKeyClauseBuilder {
    L4gOrderByKeyClauseBuilder {
        order_token,
        by_token,
        key_word_token,
        name_token,
        parts,
        arguments: None,
        eq_token: None,
        direction_token: None,
    }
}
pub struct L4gOrderByKeyClauseBuilder {
    order_token: SyntaxToken,
    by_token: SyntaxToken,
    key_word_token: SyntaxToken,
    name_token: SyntaxToken,
    parts: L4gOrderKeyPartList,
    arguments: Option<L4gArguments>,
    eq_token: Option<SyntaxToken>,
    direction_token: Option<SyntaxToken>,
}
impl L4gOrderByKeyClauseBuilder {
    pub fn with_arguments(mut self, arguments: L4gArguments) -> Self {
        self.arguments = Some(arguments);
        self
    }
    pub fn with_eq_token(mut self, eq_token: SyntaxToken) -> Self {
        self.eq_token = Some(eq_token);
        self
    }
    pub fn with_direction_token(mut self, direction_token: SyntaxToken) -> Self {
        self.direction_token = Some(direction_token);
        self
    }
    pub fn build(self) -> L4gOrderByKeyClause {
        L4gOrderByKeyClause::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_ORDER_BY_KEY_CLAUSE,
            [
                Some(SyntaxElement::Token(self.order_token)),
                Some(SyntaxElement::Token(self.by_token)),
                Some(SyntaxElement::Token(self.key_word_token)),
                Some(SyntaxElement::Token(self.name_token)),
                self.arguments
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                self.eq_token.map(|token| SyntaxElement::Token(token)),
                Some(SyntaxElement::Node(self.parts.into_syntax())),
                self.direction_token
                    .map(|token| SyntaxElement::Token(token)),
            ],
        ))
    }
}
pub fn l4g_order_by_parts_clause(
    order_token: SyntaxToken,
    by_token: SyntaxToken,
    parts: L4gOrderKeyPartList,
) -> L4gOrderByPartsClause {
    L4gOrderByPartsClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_ORDER_BY_PARTS_CLAUSE,
        [
            Some(SyntaxElement::Token(order_token)),
            Some(SyntaxElement::Token(by_token)),
            Some(SyntaxElement::Node(parts.into_syntax())),
        ],
    ))
}
pub fn l4g_order_key_part(value: AnyL4gExpression) -> L4gOrderKeyPartBuilder {
    L4gOrderKeyPartBuilder {
        value,
        direction_token: None,
    }
}
pub struct L4gOrderKeyPartBuilder {
    value: AnyL4gExpression,
    direction_token: Option<SyntaxToken>,
}
impl L4gOrderKeyPartBuilder {
    pub fn with_direction_token(mut self, direction_token: SyntaxToken) -> Self {
        self.direction_token = Some(direction_token);
        self
    }
    pub fn build(self) -> L4gOrderKeyPart {
        L4gOrderKeyPart::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_ORDER_KEY_PART,
            [
                Some(SyntaxElement::Node(self.value.into_syntax())),
                self.direction_token
                    .map(|token| SyntaxElement::Token(token)),
            ],
        ))
    }
}
pub fn l4g_order_with_clause(
    order_token: SyntaxToken,
    with_token: SyntaxToken,
    value: AnyL4gExpression,
) -> L4gOrderWithClause {
    L4gOrderWithClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_ORDER_WITH_CLAUSE,
        [
            Some(SyntaxElement::Token(order_token)),
            Some(SyntaxElement::Token(with_token)),
            Some(SyntaxElement::Node(value.into_syntax())),
        ],
    ))
}
pub fn l4g_parameters(
    l_paren_token: SyntaxToken,
    parameters: L4gParameterList,
    r_paren_token: SyntaxToken,
) -> L4gParameters {
    L4gParameters::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_PARAMETERS,
        [
            Some(SyntaxElement::Token(l_paren_token)),
            Some(SyntaxElement::Node(parameters.into_syntax())),
            Some(SyntaxElement::Token(r_paren_token)),
        ],
    ))
}
pub fn l4g_parenthesized_expression(
    l_paren_token: SyntaxToken,
    expression: AnyL4gExpression,
    r_paren_token: SyntaxToken,
) -> L4gParenthesizedExpression {
    L4gParenthesizedExpression::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_PARENTHESIZED_EXPRESSION,
        [
            Some(SyntaxElement::Token(l_paren_token)),
            Some(SyntaxElement::Node(expression.into_syntax())),
            Some(SyntaxElement::Token(r_paren_token)),
        ],
    ))
}
pub fn l4g_qualified_name(parts: L4gNamePartList) -> L4gQualifiedName {
    L4gQualifiedName::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_QUALIFIED_NAME,
        [Some(SyntaxElement::Node(parts.into_syntax()))],
    ))
}
pub fn l4g_range_expression(
    start: AnyL4gExpression,
    dot2_token: SyntaxToken,
) -> L4gRangeExpressionBuilder {
    L4gRangeExpressionBuilder {
        start,
        dot2_token,
        end: None,
    }
}
pub struct L4gRangeExpressionBuilder {
    start: AnyL4gExpression,
    dot2_token: SyntaxToken,
    end: Option<AnyL4gExpression>,
}
impl L4gRangeExpressionBuilder {
    pub fn with_end(mut self, end: AnyL4gExpression) -> Self {
        self.end = Some(end);
        self
    }
    pub fn build(self) -> L4gRangeExpression {
        L4gRangeExpression::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_RANGE_EXPRESSION,
            [
                Some(SyntaxElement::Node(self.start.into_syntax())),
                Some(SyntaxElement::Token(self.dot2_token)),
                self.end
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_read_mode(value_token_token: SyntaxToken) -> L4gReadMode {
    L4gReadMode::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_READ_MODE,
        [Some(SyntaxElement::Token(value_token_token))],
    ))
}
pub fn l4g_repeat_statement(
    repeat_token: SyntaxToken,
    body: L4gStatementList,
) -> L4gRepeatStatementBuilder {
    L4gRepeatStatementBuilder {
        repeat_token,
        body,
        until_clause: None,
    }
}
pub struct L4gRepeatStatementBuilder {
    repeat_token: SyntaxToken,
    body: L4gStatementList,
    until_clause: Option<L4gUntilClause>,
}
impl L4gRepeatStatementBuilder {
    pub fn with_until_clause(mut self, until_clause: L4gUntilClause) -> Self {
        self.until_clause = Some(until_clause);
        self
    }
    pub fn build(self) -> L4gRepeatStatement {
        L4gRepeatStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_REPEAT_STATEMENT,
            [
                Some(SyntaxElement::Token(self.repeat_token)),
                Some(SyntaxElement::Node(self.body.into_syntax())),
                self.until_clause
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_return_statement(return_token: SyntaxToken) -> L4gReturnStatementBuilder {
    L4gReturnStatementBuilder {
        return_token,
        value: None,
    }
}
pub struct L4gReturnStatementBuilder {
    return_token: SyntaxToken,
    value: Option<AnyL4gExpression>,
}
impl L4gReturnStatementBuilder {
    pub fn with_value(mut self, value: AnyL4gExpression) -> Self {
        self.value = Some(value);
        self
    }
    pub fn build(self) -> L4gReturnStatement {
        L4gReturnStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_RETURN_STATEMENT,
            [
                Some(SyntaxElement::Token(self.return_token)),
                self.value
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_root(statements: L4gStatementList, eof_token: SyntaxToken) -> L4gRootBuilder {
    L4gRootBuilder {
        statements,
        eof_token,
        bom_token: None,
    }
}
pub struct L4gRootBuilder {
    statements: L4gStatementList,
    eof_token: SyntaxToken,
    bom_token: Option<SyntaxToken>,
}
impl L4gRootBuilder {
    pub fn with_bom_token(mut self, bom_token: SyntaxToken) -> Self {
        self.bom_token = Some(bom_token);
        self
    }
    pub fn build(self) -> L4gRoot {
        L4gRoot::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_ROOT,
            [
                self.bom_token.map(|token| SyntaxElement::Token(token)),
                Some(SyntaxElement::Node(self.statements.into_syntax())),
                Some(SyntaxElement::Token(self.eof_token)),
            ],
        ))
    }
}
pub fn l4g_size_clause(
    l_paren_token: SyntaxToken,
    r_paren_token: SyntaxToken,
) -> L4gSizeClauseBuilder {
    L4gSizeClauseBuilder {
        l_paren_token,
        r_paren_token,
        size: None,
    }
}
pub struct L4gSizeClauseBuilder {
    l_paren_token: SyntaxToken,
    r_paren_token: SyntaxToken,
    size: Option<AnyL4gExpression>,
}
impl L4gSizeClauseBuilder {
    pub fn with_size(mut self, size: AnyL4gExpression) -> Self {
        self.size = Some(size);
        self
    }
    pub fn build(self) -> L4gSizeClause {
        L4gSizeClause::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_SIZE_CLAUSE,
            [
                Some(SyntaxElement::Token(self.l_paren_token)),
                self.size
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                Some(SyntaxElement::Token(self.r_paren_token)),
            ],
        ))
    }
}
pub fn l4g_sized_clause(sized_token: SyntaxToken, size: AnyL4gExpression) -> L4gSizedClause {
    L4gSizedClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_SIZED_CLAUSE,
        [
            Some(SyntaxElement::Token(sized_token)),
            Some(SyntaxElement::Node(size.into_syntax())),
        ],
    ))
}
pub fn l4g_sql_clause(sql_token: SyntaxToken, value: AnyL4gExpression) -> L4gSqlClause {
    L4gSqlClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_SQL_CLAUSE,
        [
            Some(SyntaxElement::Token(sql_token)),
            Some(SyntaxElement::Node(value.into_syntax())),
        ],
    ))
}
pub fn l4g_statement_separator(value_token_token: SyntaxToken) -> L4gStatementSeparator {
    L4gStatementSeparator::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_STATEMENT_SEPARATOR,
        [Some(SyntaxElement::Token(value_token_token))],
    ))
}
pub fn l4g_step_clause(step_token: SyntaxToken, value: AnyL4gExpression) -> L4gStepClause {
    L4gStepClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_STEP_CLAUSE,
        [
            Some(SyntaxElement::Token(step_token)),
            Some(SyntaxElement::Node(value.into_syntax())),
        ],
    ))
}
pub fn l4g_string_literal_expression(value_token: SyntaxToken) -> L4gStringLiteralExpression {
    L4gStringLiteralExpression::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_STRING_LITERAL_EXPRESSION,
        [Some(SyntaxElement::Token(value_token))],
    ))
}
pub fn l4g_subprog_statement(
    keyword_token: SyntaxToken,
    name: L4gNameBinding,
    body: L4gStatementList,
) -> L4gSubprogStatementBuilder {
    L4gSubprogStatementBuilder {
        keyword_token,
        name,
        body,
        parameters: None,
        end: None,
    }
}
pub struct L4gSubprogStatementBuilder {
    keyword_token: SyntaxToken,
    name: L4gNameBinding,
    body: L4gStatementList,
    parameters: Option<L4gParameters>,
    end: Option<L4gEndStatement>,
}
impl L4gSubprogStatementBuilder {
    pub fn with_parameters(mut self, parameters: L4gParameters) -> Self {
        self.parameters = Some(parameters);
        self
    }
    pub fn with_end(mut self, end: L4gEndStatement) -> Self {
        self.end = Some(end);
        self
    }
    pub fn build(self) -> L4gSubprogStatement {
        L4gSubprogStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_SUBPROG_STATEMENT,
            [
                Some(SyntaxElement::Token(self.keyword_token)),
                Some(SyntaxElement::Node(self.name.into_syntax())),
                self.parameters
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
                Some(SyntaxElement::Node(self.body.into_syntax())),
                self.end
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_titled_statement(
    titled_token: SyntaxToken,
    mask: L4gAliasBinding,
    value: AnyL4gExpression,
) -> L4gTitledStatement {
    L4gTitledStatement::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_TITLED_STATEMENT,
        [
            Some(SyntaxElement::Token(titled_token)),
            Some(SyntaxElement::Node(mask.into_syntax())),
            Some(SyntaxElement::Node(value.into_syntax())),
        ],
    ))
}
pub fn l4g_to_clause(to_token: SyntaxToken, value: AnyL4gExpression) -> L4gToClause {
    L4gToClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_TO_CLAUSE,
        [
            Some(SyntaxElement::Token(to_token)),
            Some(SyntaxElement::Node(value.into_syntax())),
        ],
    ))
}
pub fn l4g_transaction_block(
    begin: L4gDatabaseStatement,
    body: L4gStatementList,
) -> L4gTransactionBlockBuilder {
    L4gTransactionBlockBuilder {
        begin,
        body,
        end: None,
    }
}
pub struct L4gTransactionBlockBuilder {
    begin: L4gDatabaseStatement,
    body: L4gStatementList,
    end: Option<L4gDatabaseStatement>,
}
impl L4gTransactionBlockBuilder {
    pub fn with_end(mut self, end: L4gDatabaseStatement) -> Self {
        self.end = Some(end);
        self
    }
    pub fn build(self) -> L4gTransactionBlock {
        L4gTransactionBlock::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_TRANSACTION_BLOCK,
            [
                Some(SyntaxElement::Node(self.begin.into_syntax())),
                Some(SyntaxElement::Node(self.body.into_syntax())),
                self.end
                    .map(|token| SyntaxElement::Node(token.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_type(value_token_token: SyntaxToken) -> L4gType {
    L4gType::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_TYPE,
        [Some(SyntaxElement::Token(value_token_token))],
    ))
}
pub fn l4g_typed_declaration_statement(
    ty: L4gType,
    declarators: L4gDeclaratorList,
) -> L4gTypedDeclarationStatement {
    L4gTypedDeclarationStatement::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_TYPED_DECLARATION_STATEMENT,
        [
            Some(SyntaxElement::Node(ty.into_syntax())),
            Some(SyntaxElement::Node(declarators.into_syntax())),
        ],
    ))
}
pub fn l4g_unary_expression(
    operator_token: SyntaxToken,
    argument: AnyL4gExpression,
) -> L4gUnaryExpression {
    L4gUnaryExpression::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_UNARY_EXPRESSION,
        [
            Some(SyntaxElement::Token(operator_token)),
            Some(SyntaxElement::Node(argument.into_syntax())),
        ],
    ))
}
pub fn l4g_until_clause(until_token: SyntaxToken, condition: AnyL4gExpression) -> L4gUntilClause {
    L4gUntilClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_UNTIL_CLAUSE,
        [
            Some(SyntaxElement::Token(until_token)),
            Some(SyntaxElement::Node(condition.into_syntax())),
        ],
    ))
}
pub fn l4g_using_clause(using_token: SyntaxToken, operands: L4gExpressionList) -> L4gUsingClause {
    L4gUsingClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_USING_CLAUSE,
        [
            Some(SyntaxElement::Token(using_token)),
            Some(SyntaxElement::Node(operands.into_syntax())),
        ],
    ))
}
pub fn l4g_when_clause(
    when_token: SyntaxToken,
    values: L4gExpressionList,
    body: L4gStatementList,
) -> L4gWhenClause {
    L4gWhenClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_WHEN_CLAUSE,
        [
            Some(SyntaxElement::Token(when_token)),
            Some(SyntaxElement::Node(values.into_syntax())),
            Some(SyntaxElement::Node(body.into_syntax())),
        ],
    ))
}
pub fn l4g_when_default_clause(
    default_token: SyntaxToken,
    body: L4gStatementList,
) -> L4gWhenDefaultClauseBuilder {
    L4gWhenDefaultClauseBuilder {
        default_token,
        body,
        when_token: None,
    }
}
pub struct L4gWhenDefaultClauseBuilder {
    default_token: SyntaxToken,
    body: L4gStatementList,
    when_token: Option<SyntaxToken>,
}
impl L4gWhenDefaultClauseBuilder {
    pub fn with_when_token(mut self, when_token: SyntaxToken) -> Self {
        self.when_token = Some(when_token);
        self
    }
    pub fn build(self) -> L4gWhenDefaultClause {
        L4gWhenDefaultClause::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_WHEN_DEFAULT_CLAUSE,
            [
                self.when_token.map(|token| SyntaxElement::Token(token)),
                Some(SyntaxElement::Token(self.default_token)),
                Some(SyntaxElement::Node(self.body.into_syntax())),
            ],
        ))
    }
}
pub fn l4g_where_clause(where_token: SyntaxToken, condition: AnyL4gExpression) -> L4gWhereClause {
    L4gWhereClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_WHERE_CLAUSE,
        [
            Some(SyntaxElement::Token(where_token)),
            Some(SyntaxElement::Node(condition.into_syntax())),
        ],
    ))
}
pub fn l4g_while_statement(
    while_token: SyntaxToken,
    condition: AnyL4gExpression,
    body: L4gStatementList,
) -> L4gWhileStatementBuilder {
    L4gWhileStatementBuilder {
        while_token,
        condition,
        body,
        wend_token: None,
    }
}
pub struct L4gWhileStatementBuilder {
    while_token: SyntaxToken,
    condition: AnyL4gExpression,
    body: L4gStatementList,
    wend_token: Option<SyntaxToken>,
}
impl L4gWhileStatementBuilder {
    pub fn with_wend_token(mut self, wend_token: SyntaxToken) -> Self {
        self.wend_token = Some(wend_token);
        self
    }
    pub fn build(self) -> L4gWhileStatement {
        L4gWhileStatement::unwrap_cast(SyntaxNode::new_detached(
            L4gSyntaxKind::L4G_WHILE_STATEMENT,
            [
                Some(SyntaxElement::Token(self.while_token)),
                Some(SyntaxElement::Node(self.condition.into_syntax())),
                Some(SyntaxElement::Node(self.body.into_syntax())),
                self.wend_token.map(|token| SyntaxElement::Token(token)),
            ],
        ))
    }
}
pub fn l4g_with_assignment(
    target: AnyL4gExpression,
    operator_token: SyntaxToken,
    value: AnyL4gExpression,
) -> L4gWithAssignment {
    L4gWithAssignment::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_WITH_ASSIGNMENT,
        [
            Some(SyntaxElement::Node(target.into_syntax())),
            Some(SyntaxElement::Token(operator_token)),
            Some(SyntaxElement::Node(value.into_syntax())),
        ],
    ))
}
pub fn l4g_with_clause(with_token: SyntaxToken, operands: L4gWithOperandList) -> L4gWithClause {
    L4gWithClause::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_WITH_CLAUSE,
        [
            Some(SyntaxElement::Token(with_token)),
            Some(SyntaxElement::Node(operands.into_syntax())),
        ],
    ))
}
pub fn l4g_case_clause_list<I>(items: I) -> L4gCaseClauseList
where
    I: IntoIterator<Item = AnyL4gCaseClause>,
    I::IntoIter: ExactSizeIterator,
{
    L4gCaseClauseList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_CASE_CLAUSE_LIST,
        items
            .into_iter()
            .map(|item| Some(item.into_syntax().into())),
    ))
}
pub fn l4g_clause_list<I>(items: I) -> L4gClauseList
where
    I: IntoIterator<Item = AnyL4gClause>,
    I::IntoIter: ExactSizeIterator,
{
    L4gClauseList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_CLAUSE_LIST,
        items
            .into_iter()
            .map(|item| Some(item.into_syntax().into())),
    ))
}
pub fn l4g_command_argument_list<I>(items: I) -> L4gCommandArgumentList
where
    I: IntoIterator<Item = AnyL4gCommandArgument>,
    I::IntoIter: ExactSizeIterator,
{
    L4gCommandArgumentList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_COMMAND_ARGUMENT_LIST,
        items
            .into_iter()
            .map(|item| Some(item.into_syntax().into())),
    ))
}
pub fn l4g_control_clause_list<I>(items: I) -> L4gControlClauseList
where
    I: IntoIterator<Item = AnyL4gControlClause>,
    I::IntoIter: ExactSizeIterator,
{
    L4gControlClauseList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_CONTROL_CLAUSE_LIST,
        items
            .into_iter()
            .map(|item| Some(item.into_syntax().into())),
    ))
}
pub fn l4g_control_column_list<I>(items: I) -> L4gControlColumnList
where
    I: IntoIterator<Item = L4gControlColumn>,
    I::IntoIter: ExactSizeIterator,
{
    L4gControlColumnList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_CONTROL_COLUMN_LIST,
        items
            .into_iter()
            .map(|item| Some(item.into_syntax().into())),
    ))
}
pub fn l4g_declarator_list<I, S>(items: I, separators: S) -> L4gDeclaratorList
where
    I: IntoIterator<Item = AnyL4gDeclarator>,
    I::IntoIter: ExactSizeIterator,
    S: IntoIterator<Item = L4gSyntaxToken>,
    S::IntoIter: ExactSizeIterator,
{
    let mut items = items.into_iter();
    let mut separators = separators.into_iter();
    let length = items.len() + separators.len();
    L4gDeclaratorList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_DECLARATOR_LIST,
        (0..length).map(|index| {
            if index % 2 == 0 {
                Some(items.next()?.into_syntax().into())
            } else {
                Some(separators.next()?.into())
            }
        }),
    ))
}
pub fn l4g_dimension_bound_list<I, S>(items: I, separators: S) -> L4gDimensionBoundList
where
    I: IntoIterator<Item = AnyL4gDimensionBound>,
    I::IntoIter: ExactSizeIterator,
    S: IntoIterator<Item = L4gSyntaxToken>,
    S::IntoIter: ExactSizeIterator,
{
    let mut items = items.into_iter();
    let mut separators = separators.into_iter();
    let length = items.len() + separators.len();
    L4gDimensionBoundList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_DIMENSION_BOUND_LIST,
        (0..length).map(|index| {
            if index % 2 == 0 {
                Some(items.next()?.into_syntax().into())
            } else {
                Some(separators.next()?.into())
            }
        }),
    ))
}
pub fn l4g_dimension_list<I>(items: I) -> L4gDimensionList
where
    I: IntoIterator<Item = L4gDimension>,
    I::IntoIter: ExactSizeIterator,
{
    L4gDimensionList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_DIMENSION_LIST,
        items
            .into_iter()
            .map(|item| Some(item.into_syntax().into())),
    ))
}
pub fn l4g_elsif_clause_list<I>(items: I) -> L4gElsifClauseList
where
    I: IntoIterator<Item = L4gElsifClause>,
    I::IntoIter: ExactSizeIterator,
{
    L4gElsifClauseList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_ELSIF_CLAUSE_LIST,
        items
            .into_iter()
            .map(|item| Some(item.into_syntax().into())),
    ))
}
pub fn l4g_expression_list<I, S>(items: I, separators: S) -> L4gExpressionList
where
    I: IntoIterator<Item = AnyL4gExpression>,
    I::IntoIter: ExactSizeIterator,
    S: IntoIterator<Item = L4gSyntaxToken>,
    S::IntoIter: ExactSizeIterator,
{
    let mut items = items.into_iter();
    let mut separators = separators.into_iter();
    let length = items.len() + separators.len();
    L4gExpressionList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_EXPRESSION_LIST,
        (0..length).map(|index| {
            if index % 2 == 0 {
                Some(items.next()?.into_syntax().into())
            } else {
                Some(separators.next()?.into())
            }
        }),
    ))
}
pub fn l4g_file_column_list<I, S>(items: I, separators: S) -> L4gFileColumnList
where
    I: IntoIterator<Item = AnyL4gFileColumn>,
    I::IntoIter: ExactSizeIterator,
    S: IntoIterator<Item = L4gSyntaxToken>,
    S::IntoIter: ExactSizeIterator,
{
    let mut items = items.into_iter();
    let mut separators = separators.into_iter();
    let length = items.len() + separators.len();
    L4gFileColumnList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_FILE_COLUMN_LIST,
        (0..length).map(|index| {
            if index % 2 == 0 {
                Some(items.next()?.into_syntax().into())
            } else {
                Some(separators.next()?.into())
            }
        }),
    ))
}
pub fn l4g_file_declarator_list<I, S>(items: I, separators: S) -> L4gFileDeclaratorList
where
    I: IntoIterator<Item = AnyL4gFileDeclarator>,
    I::IntoIter: ExactSizeIterator,
    S: IntoIterator<Item = L4gSyntaxToken>,
    S::IntoIter: ExactSizeIterator,
{
    let mut items = items.into_iter();
    let mut separators = separators.into_iter();
    let length = items.len() + separators.len();
    L4gFileDeclaratorList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_FILE_DECLARATOR_LIST,
        (0..length).map(|index| {
            if index % 2 == 0 {
                Some(items.next()?.into_syntax().into())
            } else {
                Some(separators.next()?.into())
            }
        }),
    ))
}
pub fn l4g_for_column_list<I, S>(items: I, separators: S) -> L4gForColumnList
where
    I: IntoIterator<Item = AnyL4gForColumn>,
    I::IntoIter: ExactSizeIterator,
    S: IntoIterator<Item = L4gSyntaxToken>,
    S::IntoIter: ExactSizeIterator,
{
    let mut items = items.into_iter();
    let mut separators = separators.into_iter();
    let length = items.len() + separators.len();
    L4gForColumnList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_FOR_COLUMN_LIST,
        (0..length).map(|index| {
            if index % 2 == 0 {
                Some(items.next()?.into_syntax().into())
            } else {
                Some(separators.next()?.into())
            }
        }),
    ))
}
pub fn l4g_key_value_list<I, S>(items: I, separators: S) -> L4gKeyValueList
where
    I: IntoIterator<Item = AnyL4gExpression>,
    I::IntoIter: ExactSizeIterator,
    S: IntoIterator<Item = L4gSyntaxToken>,
    S::IntoIter: ExactSizeIterator,
{
    let mut items = items.into_iter();
    let mut separators = separators.into_iter();
    let length = items.len() + separators.len();
    L4gKeyValueList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_KEY_VALUE_LIST,
        (0..length).map(|index| {
            if index % 2 == 0 {
                Some(items.next()?.into_syntax().into())
            } else {
                Some(separators.next()?.into())
            }
        }),
    ))
}
pub fn l4g_mask_declarator_list<I, S>(items: I, separators: S) -> L4gMaskDeclaratorList
where
    I: IntoIterator<Item = AnyL4gMaskDeclarator>,
    I::IntoIter: ExactSizeIterator,
    S: IntoIterator<Item = L4gSyntaxToken>,
    S::IntoIter: ExactSizeIterator,
{
    let mut items = items.into_iter();
    let mut separators = separators.into_iter();
    let length = items.len() + separators.len();
    L4gMaskDeclaratorList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_MASK_DECLARATOR_LIST,
        (0..length).map(|index| {
            if index % 2 == 0 {
                Some(items.next()?.into_syntax().into())
            } else {
                Some(separators.next()?.into())
            }
        }),
    ))
}
pub fn l4g_name_part_list<I, S>(items: I, separators: S) -> L4gNamePartList
where
    I: IntoIterator<Item = AnyL4gNamePart>,
    I::IntoIter: ExactSizeIterator,
    S: IntoIterator<Item = L4gSyntaxToken>,
    S::IntoIter: ExactSizeIterator,
{
    let mut items = items.into_iter();
    let mut separators = separators.into_iter();
    let length = items.len() + separators.len();
    L4gNamePartList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_NAME_PART_LIST,
        (0..length).map(|index| {
            if index % 2 == 0 {
                Some(items.next()?.into_syntax().into())
            } else {
                Some(separators.next()?.into())
            }
        }),
    ))
}
pub fn l4g_order_key_part_list<I, S>(items: I, separators: S) -> L4gOrderKeyPartList
where
    I: IntoIterator<Item = L4gOrderKeyPart>,
    I::IntoIter: ExactSizeIterator,
    S: IntoIterator<Item = L4gSyntaxToken>,
    S::IntoIter: ExactSizeIterator,
{
    let mut items = items.into_iter();
    let mut separators = separators.into_iter();
    let length = items.len() + separators.len();
    L4gOrderKeyPartList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_ORDER_KEY_PART_LIST,
        (0..length).map(|index| {
            if index % 2 == 0 {
                Some(items.next()?.into_syntax().into())
            } else {
                Some(separators.next()?.into())
            }
        }),
    ))
}
pub fn l4g_parameter_list<I, S>(items: I, separators: S) -> L4gParameterList
where
    I: IntoIterator<Item = AnyL4gParameter>,
    I::IntoIter: ExactSizeIterator,
    S: IntoIterator<Item = L4gSyntaxToken>,
    S::IntoIter: ExactSizeIterator,
{
    let mut items = items.into_iter();
    let mut separators = separators.into_iter();
    let length = items.len() + separators.len();
    L4gParameterList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_PARAMETER_LIST,
        (0..length).map(|index| {
            if index % 2 == 0 {
                Some(items.next()?.into_syntax().into())
            } else {
                Some(separators.next()?.into())
            }
        }),
    ))
}
pub fn l4g_statement_list<I>(items: I) -> L4gStatementList
where
    I: IntoIterator<Item = AnyL4gStatement>,
    I::IntoIter: ExactSizeIterator,
{
    L4gStatementList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_STATEMENT_LIST,
        items
            .into_iter()
            .map(|item| Some(item.into_syntax().into())),
    ))
}
pub fn l4g_with_operand_list<I, S>(items: I, separators: S) -> L4gWithOperandList
where
    I: IntoIterator<Item = AnyL4gWithOperand>,
    I::IntoIter: ExactSizeIterator,
    S: IntoIterator<Item = L4gSyntaxToken>,
    S::IntoIter: ExactSizeIterator,
{
    let mut items = items.into_iter();
    let mut separators = separators.into_iter();
    let length = items.len() + separators.len();
    L4gWithOperandList::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_WITH_OPERAND_LIST,
        (0..length).map(|index| {
            if index % 2 == 0 {
                Some(items.next()?.into_syntax().into())
            } else {
                Some(separators.next()?.into())
            }
        }),
    ))
}
pub fn l4g_bogus<I>(slots: I) -> L4gBogus
where
    I: IntoIterator<Item = Option<SyntaxElement>>,
    I::IntoIter: ExactSizeIterator,
{
    L4gBogus::unwrap_cast(SyntaxNode::new_detached(L4gSyntaxKind::L4G_BOGUS, slots))
}
pub fn l4g_bogus_declarator<I>(slots: I) -> L4gBogusDeclarator
where
    I: IntoIterator<Item = Option<SyntaxElement>>,
    I::IntoIter: ExactSizeIterator,
{
    L4gBogusDeclarator::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_BOGUS_DECLARATOR,
        slots,
    ))
}
pub fn l4g_bogus_expression<I>(slots: I) -> L4gBogusExpression
where
    I: IntoIterator<Item = Option<SyntaxElement>>,
    I::IntoIter: ExactSizeIterator,
{
    L4gBogusExpression::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_BOGUS_EXPRESSION,
        slots,
    ))
}
pub fn l4g_bogus_file_column<I>(slots: I) -> L4gBogusFileColumn
where
    I: IntoIterator<Item = Option<SyntaxElement>>,
    I::IntoIter: ExactSizeIterator,
{
    L4gBogusFileColumn::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_BOGUS_FILE_COLUMN,
        slots,
    ))
}
pub fn l4g_bogus_file_declarator<I>(slots: I) -> L4gBogusFileDeclarator
where
    I: IntoIterator<Item = Option<SyntaxElement>>,
    I::IntoIter: ExactSizeIterator,
{
    L4gBogusFileDeclarator::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_BOGUS_FILE_DECLARATOR,
        slots,
    ))
}
pub fn l4g_bogus_for_column<I>(slots: I) -> L4gBogusForColumn
where
    I: IntoIterator<Item = Option<SyntaxElement>>,
    I::IntoIter: ExactSizeIterator,
{
    L4gBogusForColumn::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_BOGUS_FOR_COLUMN,
        slots,
    ))
}
pub fn l4g_bogus_mask_declarator<I>(slots: I) -> L4gBogusMaskDeclarator
where
    I: IntoIterator<Item = Option<SyntaxElement>>,
    I::IntoIter: ExactSizeIterator,
{
    L4gBogusMaskDeclarator::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_BOGUS_MASK_DECLARATOR,
        slots,
    ))
}
pub fn l4g_bogus_name_part<I>(slots: I) -> L4gBogusNamePart
where
    I: IntoIterator<Item = Option<SyntaxElement>>,
    I::IntoIter: ExactSizeIterator,
{
    L4gBogusNamePart::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_BOGUS_NAME_PART,
        slots,
    ))
}
pub fn l4g_bogus_parameter<I>(slots: I) -> L4gBogusParameter
where
    I: IntoIterator<Item = Option<SyntaxElement>>,
    I::IntoIter: ExactSizeIterator,
{
    L4gBogusParameter::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_BOGUS_PARAMETER,
        slots,
    ))
}
pub fn l4g_bogus_statement<I>(slots: I) -> L4gBogusStatement
where
    I: IntoIterator<Item = Option<SyntaxElement>>,
    I::IntoIter: ExactSizeIterator,
{
    L4gBogusStatement::unwrap_cast(SyntaxNode::new_detached(
        L4gSyntaxKind::L4G_BOGUS_STATEMENT,
        slots,
    ))
}
