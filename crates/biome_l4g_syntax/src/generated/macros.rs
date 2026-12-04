//! Generated file, do not edit by hand, see `xtask/codegen`

#[doc = r" Reconstruct an AstNode from a SyntaxNode"]
#[doc = r""]
#[doc = r" This macros performs a match over the [kind](biome_rowan::SyntaxNode::kind)"]
#[doc = r" of the provided [biome_rowan::SyntaxNode] and constructs the appropriate"]
#[doc = r" AstNode type for it, then execute the provided expression over it."]
#[doc = r""]
#[doc = r" # Examples"]
#[doc = r""]
#[doc = r" ```ignore"]
#[doc = r" map_syntax_node!(syntax_node, node => node.format())"]
#[doc = r" ```"]
#[macro_export]
macro_rules! map_syntax_node {
    ($ node : expr , $ pattern : pat => $ body : expr) => {
        match $node {
            node => match $crate::L4gSyntaxNode::kind(&node) {
                $crate::L4gSyntaxKind::L4G_ALIAS_BINDING => {
                    let $pattern = unsafe { $crate::L4gAliasBinding::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_ALIAS_REFERENCE => {
                    let $pattern = unsafe { $crate::L4gAliasReference::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_ALLOC_GROUP_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gAllocGroupClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_ARGUMENTS => {
                    let $pattern = unsafe { $crate::L4gArguments::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_AS_ALIAS_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gAsAliasClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_AS_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gAsClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_ASSIGNMENT_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gAssignmentStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_BINARY_EXPRESSION => {
                    let $pattern = unsafe { $crate::L4gBinaryExpression::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CALL_EXPRESSION => {
                    let $pattern = unsafe { $crate::L4gCallExpression::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CALL_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gCallStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CALL_WITH_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gCallWithClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CASE_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gCaseStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CLASS_PREFIX => {
                    let $pattern = unsafe { $crate::L4gClassPrefix::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CLASS_REFERENCE => {
                    let $pattern = unsafe { $crate::L4gClassReference::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_COMMAND_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gCommandClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_COMMAND_PUNCTUATION => {
                    let $pattern = unsafe { $crate::L4gCommandPunctuation::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_COMMAND_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gCommandStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CONTROL_BOX_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gControlBoxClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CONTROL_COLUMN => {
                    let $pattern = unsafe { $crate::L4gControlColumn::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CONTROL_COLUMN_USING => {
                    let $pattern = unsafe { $crate::L4gControlColumnUsing::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CONTROL_DECLARATION_STATEMENT => {
                    let $pattern =
                        unsafe { $crate::L4gControlDeclarationStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CONTROL_FOLDER_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gControlFolderClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CONTROL_MASK_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gControlMaskClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CONTROL_WITH_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gControlWithClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CONTROL_WORD_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gControlWordClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_DATABASE_KEY => {
                    let $pattern = unsafe { $crate::L4gDatabaseKey::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_DATABASE_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gDatabaseStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_DATE_LITERAL_EXPRESSION => {
                    let $pattern = unsafe { $crate::L4gDateLiteralExpression::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_DECLARATION_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gDeclarationStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_DECLARATOR => {
                    let $pattern = unsafe { $crate::L4gDeclarator::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_DIMENSION => {
                    let $pattern = unsafe { $crate::L4gDimension::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_DYNAMIC_CALL_TARGET => {
                    let $pattern = unsafe { $crate::L4gDynamicCallTarget::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_DYNAMIC_FILE_NAME => {
                    let $pattern = unsafe { $crate::L4gDynamicFileName::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_DYNAMIC_FUNC_EXPRESSION => {
                    let $pattern = unsafe { $crate::L4gDynamicFuncExpression::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_DYNAMIC_USING_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gDynamicUsingClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_ELSE_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gElseClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_ELSIF_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gElsifClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_END_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gEndStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_EXPRESSION_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gExpressionStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FIELD_REFERENCE => {
                    let $pattern = unsafe { $crate::L4gFieldReference::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FILE_COLUMN => {
                    let $pattern = unsafe { $crate::L4gFileColumn::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FILE_COLUMNS_DECLARATION_STATEMENT => {
                    let $pattern =
                        unsafe { $crate::L4gFileColumnsDeclarationStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FILE_DECLARATION_STATEMENT => {
                    let $pattern =
                        unsafe { $crate::L4gFileDeclarationStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FILE_DECLARATOR => {
                    let $pattern = unsafe { $crate::L4gFileDeclarator::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FILE_NAME_COLUMN => {
                    let $pattern = unsafe { $crate::L4gFileNameColumn::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FILE_SOURCE_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gFileSourceClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FILE_SYSTEM_SOURCE_CLAUSE => {
                    let $pattern =
                        unsafe { $crate::L4gFileSystemSourceClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FOR_COLUMN => {
                    let $pattern = unsafe { $crate::L4gForColumn::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FOR_COLUMNS => {
                    let $pattern = unsafe { $crate::L4gForColumns::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FOR_INDEX_HEADER => {
                    let $pattern = unsafe { $crate::L4gForIndexHeader::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FOR_KEY_HEADER => {
                    let $pattern = unsafe { $crate::L4gForKeyHeader::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FOR_LIST_HEADER => {
                    let $pattern = unsafe { $crate::L4gForListHeader::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FOR_SQL_HEADER => {
                    let $pattern = unsafe { $crate::L4gForSqlHeader::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FOR_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gForStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FROM_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gFromClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FUNC_EXPRESSION => {
                    let $pattern = unsafe { $crate::L4gFuncExpression::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_GOSUB_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gGosubStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_GOTO_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gGotoStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_HANDLER_TITLE => {
                    let $pattern = unsafe { $crate::L4gHandlerTitle::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_IF_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gIfStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_JAVA_BRIDGE_CALL_EXPRESSION => {
                    let $pattern =
                        unsafe { $crate::L4gJavaBridgeCallExpression::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_KEY_VALUE_EXPRESSION => {
                    let $pattern = unsafe { $crate::L4gKeyValueExpression::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_LABEL_BINDING => {
                    let $pattern = unsafe { $crate::L4gLabelBinding::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_LABEL_BLOCK => {
                    let $pattern = unsafe { $crate::L4gLabelBlock::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_LABEL_REFERENCE => {
                    let $pattern = unsafe { $crate::L4gLabelReference::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_LABEL_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gLabelStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_LEGACY_ALLOC_GROUP => {
                    let $pattern = unsafe { $crate::L4gLegacyAllocGroup::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_LITERAL_NAME => {
                    let $pattern = unsafe { $crate::L4gLiteralName::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_LOCK_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gLockStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_MASK_DECLARATION_STATEMENT => {
                    let $pattern =
                        unsafe { $crate::L4gMaskDeclarationStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_MASK_DECLARATOR => {
                    let $pattern = unsafe { $crate::L4gMaskDeclarator::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_MEMBER_EXPRESSION => {
                    let $pattern = unsafe { $crate::L4gMemberExpression::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_NAME_BINDING => {
                    let $pattern = unsafe { $crate::L4gNameBinding::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_NAME_REFERENCE => {
                    let $pattern = unsafe { $crate::L4gNameReference::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_NEW_INSTANCE_EXPRESSION => {
                    let $pattern = unsafe { $crate::L4gNewInstanceExpression::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_NEXT_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gNextClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_NUMBER_LITERAL_EXPRESSION => {
                    let $pattern =
                        unsafe { $crate::L4gNumberLiteralExpression::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_OMITTED_BOUND => {
                    let $pattern = unsafe { $crate::L4gOmittedBound::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_ON_ERROR_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gOnErrorStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_ON_EVENT_CALL_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gOnEventCallStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_ON_EVENT_GOSUB_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gOnEventGosubStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_ORDER_BY_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gOrderByClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_ORDER_BY_KEY_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gOrderByKeyClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_ORDER_BY_PARTS_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gOrderByPartsClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_ORDER_KEY_PART => {
                    let $pattern = unsafe { $crate::L4gOrderKeyPart::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_ORDER_WITH_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gOrderWithClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_PARAMETERS => {
                    let $pattern = unsafe { $crate::L4gParameters::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_PARENTHESIZED_EXPRESSION => {
                    let $pattern =
                        unsafe { $crate::L4gParenthesizedExpression::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_QUALIFIED_NAME => {
                    let $pattern = unsafe { $crate::L4gQualifiedName::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_RANGE_EXPRESSION => {
                    let $pattern = unsafe { $crate::L4gRangeExpression::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_READ_MODE => {
                    let $pattern = unsafe { $crate::L4gReadMode::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_REPEAT_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gRepeatStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_RETURN_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gReturnStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_ROOT => {
                    let $pattern = unsafe { $crate::L4gRoot::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_SIZE_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gSizeClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_SIZED_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gSizedClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_SQL_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gSqlClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_STATEMENT_SEPARATOR => {
                    let $pattern = unsafe { $crate::L4gStatementSeparator::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_STEP_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gStepClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_STRING_LITERAL_EXPRESSION => {
                    let $pattern =
                        unsafe { $crate::L4gStringLiteralExpression::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_SUBPROG_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gSubprogStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_TITLED_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gTitledStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_TO_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gToClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_TRANSACTION_BLOCK => {
                    let $pattern = unsafe { $crate::L4gTransactionBlock::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_TYPE => {
                    let $pattern = unsafe { $crate::L4gType::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_TYPED_DECLARATION_STATEMENT => {
                    let $pattern =
                        unsafe { $crate::L4gTypedDeclarationStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_UNARY_EXPRESSION => {
                    let $pattern = unsafe { $crate::L4gUnaryExpression::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_UNTIL_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gUntilClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_USING_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gUsingClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_WHEN_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gWhenClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_WHEN_DEFAULT_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gWhenDefaultClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_WHERE_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gWhereClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_WHILE_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gWhileStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_WITH_ASSIGNMENT => {
                    let $pattern = unsafe { $crate::L4gWithAssignment::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_WITH_CLAUSE => {
                    let $pattern = unsafe { $crate::L4gWithClause::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_BOGUS => {
                    let $pattern = unsafe { $crate::L4gBogus::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_BOGUS_DECLARATOR => {
                    let $pattern = unsafe { $crate::L4gBogusDeclarator::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_BOGUS_EXPRESSION => {
                    let $pattern = unsafe { $crate::L4gBogusExpression::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_BOGUS_FILE_COLUMN => {
                    let $pattern = unsafe { $crate::L4gBogusFileColumn::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_BOGUS_FILE_DECLARATOR => {
                    let $pattern = unsafe { $crate::L4gBogusFileDeclarator::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_BOGUS_FOR_COLUMN => {
                    let $pattern = unsafe { $crate::L4gBogusForColumn::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_BOGUS_MASK_DECLARATOR => {
                    let $pattern = unsafe { $crate::L4gBogusMaskDeclarator::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_BOGUS_NAME_PART => {
                    let $pattern = unsafe { $crate::L4gBogusNamePart::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_BOGUS_PARAMETER => {
                    let $pattern = unsafe { $crate::L4gBogusParameter::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_BOGUS_STATEMENT => {
                    let $pattern = unsafe { $crate::L4gBogusStatement::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CASE_CLAUSE_LIST => {
                    let $pattern = unsafe { $crate::L4gCaseClauseList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CLAUSE_LIST => {
                    let $pattern = unsafe { $crate::L4gClauseList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_COMMAND_ARGUMENT_LIST => {
                    let $pattern = unsafe { $crate::L4gCommandArgumentList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CONTROL_CLAUSE_LIST => {
                    let $pattern = unsafe { $crate::L4gControlClauseList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_CONTROL_COLUMN_LIST => {
                    let $pattern = unsafe { $crate::L4gControlColumnList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_DECLARATOR_LIST => {
                    let $pattern = unsafe { $crate::L4gDeclaratorList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_DIMENSION_BOUND_LIST => {
                    let $pattern = unsafe { $crate::L4gDimensionBoundList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_DIMENSION_LIST => {
                    let $pattern = unsafe { $crate::L4gDimensionList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_ELSIF_CLAUSE_LIST => {
                    let $pattern = unsafe { $crate::L4gElsifClauseList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_EXPRESSION_LIST => {
                    let $pattern = unsafe { $crate::L4gExpressionList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FILE_COLUMN_LIST => {
                    let $pattern = unsafe { $crate::L4gFileColumnList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FILE_DECLARATOR_LIST => {
                    let $pattern = unsafe { $crate::L4gFileDeclaratorList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_FOR_COLUMN_LIST => {
                    let $pattern = unsafe { $crate::L4gForColumnList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_KEY_VALUE_LIST => {
                    let $pattern = unsafe { $crate::L4gKeyValueList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_MASK_DECLARATOR_LIST => {
                    let $pattern = unsafe { $crate::L4gMaskDeclaratorList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_NAME_PART_LIST => {
                    let $pattern = unsafe { $crate::L4gNamePartList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_ORDER_KEY_PART_LIST => {
                    let $pattern = unsafe { $crate::L4gOrderKeyPartList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_PARAMETER_LIST => {
                    let $pattern = unsafe { $crate::L4gParameterList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_STATEMENT_LIST => {
                    let $pattern = unsafe { $crate::L4gStatementList::new_unchecked(node) };
                    $body
                }
                $crate::L4gSyntaxKind::L4G_WITH_OPERAND_LIST => {
                    let $pattern = unsafe { $crate::L4gWithOperandList::new_unchecked(node) };
                    $body
                }
                _ => unreachable!(),
            },
        }
    };
}
pub(crate) use map_syntax_node;
