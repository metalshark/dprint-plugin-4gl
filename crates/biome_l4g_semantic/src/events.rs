//! Semantic events: what a walk over a script's units finds, in source order, before any name is resolved.
//!
//! The extractor does not resolve anything. The builder turns the events into bindings, references, aliases, calls and
//! the other parts of the model. The events of a unit sit between its [`SemanticEvent::EnterUnit`] and
//! [`SemanticEvent::ExitUnit`]; the declarations of a unit come first, then the rest in source order.

use crate::assembly::{names_in, names_in_node};
use crate::calls::{L4gCallee, callee_of};
use crate::units::{L4gDeclaredName, L4gUnit};
use biome_l4g_syntax::syntax_ext::{
    L4gClassKind, L4gDatabaseVerb, L4gTableAccess, L4gTableName, normalize_name,
};
use biome_l4g_syntax::{
    AnyL4gExpression, AnyL4gForHeader, L4gAssignmentStatement, L4gCallExpression,
    L4gClassReference, L4gCommandStatement, L4gDatabaseStatement, L4gFieldReference,
    L4gFileDeclarationStatement, L4gForStatement, L4gNameReference, L4gSyntaxKind, L4gSyntaxNode,
    is_builtin_function,
};
use biome_rowan::{AstNode, AstNodeList, AstSeparatedList, TextRange};
use biome_string_case::StrLikeExtension;
use rustc_hash::FxHashSet;

/// How a reference uses a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Access {
    Read,
    Write,
    /// `X += 1`.
    ReadWrite,
}

impl Access {
    /// `true` for [`Access::Write`] and [`Access::ReadWrite`].
    pub fn writes(self) -> bool {
        !matches!(self, Self::Read)
    }

    /// `true` for [`Access::Read`] and [`Access::ReadWrite`].
    pub fn reads(self) -> bool {
        !matches!(self, Self::Write)
    }
}

/// Where a reference sits. A bare name in a database clause may be a column of the table, not a variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RefContext {
    Normal,
    /// In a `Where`, `With` or `Order` clause of a database statement, a file declaration or a `For` header.
    DatabaseClause,
    /// An argument of a command such as `Openo` or `Wrseq`, whose words are not always variables.
    Command,
}

/// A name used as a variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceEvent {
    /// Upper case.
    pub name: String,
    pub range: TextRange,
    pub access: Access,
    pub context: RefContext,
    /// The scope code of `[L]NAME`, upper case.
    pub scope_code: Option<char>,
}

/// How an alias comes to exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AliasKind {
    /// `Local File TABLE [ALIAS]`.
    File,
    /// `Link ... As [ALIAS]`: a combination of aliases.
    Link,
    /// `As [ALIAS]` on an `Execsql` or a `For ... Sql`: the rows of a query.
    Result,
}

/// An alias introduced by a declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AliasDeclarationEvent {
    pub alias: String,
    pub range: TextRange,
    pub kind: AliasKind,
    /// The table of a file declaration.
    pub table: Option<L4gTableName>,
    /// The aliases a `Link` combines.
    pub linked: Vec<String>,
}

/// A statement that reads or writes the table of an alias.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableAccessEvent {
    /// `None` when the statement names no file alias.
    pub alias: Option<String>,
    /// The verb as written, lower case.
    pub verb: String,
    pub access: L4gTableAccess,
    pub range: TextRange,
}

/// What a `[CLASS:NAME]FIELD` names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldOwner {
    Alias(String),
    Mask(String),
}

/// A field of a file alias or a mask: `[F:ALIAS]FIELD`, `[ALIAS]FIELD`, `[M:MASK]FIELD`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldUseEvent {
    pub owner: FieldOwner,
    /// Upper case.
    pub field: String,
    pub range: TextRange,
    pub access: Access,
}

/// What an assignment writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssignTarget {
    /// `X = ...`, `X(2) = ...`, `[L]X = ...`.
    Variable(String),
    /// `[F:ALIAS]FIELD = ...`.
    Field { alias: String, field: String },
    /// `[M:MASK]FIELD = ...`.
    MaskField { mask: String, field: String },
    /// `[F:A] = [F:B]`: a whole record.
    Record { alias: String },
    /// A member or any other form.
    Other,
}

/// `TARGET = VALUE` (also `+=`, `-=`, `*=`, `/=`).
#[derive(Debug, Clone)]
pub struct AssignmentEvent {
    pub target: AssignTarget,
    pub range: TextRange,
    pub value: AnyL4gExpression,
    /// `true` for `+=`.
    pub appends: bool,
    /// `true` when the target is one element of an array: `X(2) = ...`.
    pub element: bool,
    /// The names the value reads, upper case.
    pub names: Vec<String>,
}

/// A call or jump, with the names its arguments read.
#[derive(Debug, Clone)]
pub struct CallEvent {
    pub callee: L4gCallee,
    pub names: Vec<String>,
}

/// A built-in function call: `left$(A, 2)`, `evalue(X)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionCallEvent {
    /// Lower case.
    pub name: String,
    pub range: TextRange,
    pub names: Vec<String>,
}

/// A command statement: `Openo`, `Wrseq`, `System`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandEvent {
    /// Lower case.
    pub verb: String,
    pub range: TextRange,
    pub names: Vec<String>,
}

/// The two statements that run SQL text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecsqlKind {
    Execsql,
    /// `For (Char X) From "5" Sql ... Next`.
    ForCursor,
}

/// A statement that runs SQL text.
#[derive(Debug, Clone)]
pub struct ExecsqlEvent {
    pub kind: ExecsqlKind,
    /// The statement; for a `For` loop, from `For` to the end of its header.
    pub range: TextRange,
    /// The operand of `Sql`.
    pub sql: Option<AnyL4gExpression>,
    /// The `From` operand, when a literal.
    pub from: Option<String>,
}

/// A transaction statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransactionEvent {
    pub verb: L4gDatabaseVerb,
    pub range: TextRange,
}

/// A value written to a table field by `Update ... With FIELD = VALUE` or `[F:ALIAS]FIELD = VALUE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableWriteEvent {
    pub alias: Option<String>,
    pub range: TextRange,
    pub names: Vec<String>,
}

/// One event.
#[derive(Debug, Clone)]
pub enum SemanticEvent {
    /// The unit with this index in [`crate::SemanticModel::units`] starts.
    EnterUnit {
        index: usize,
    },
    ExitUnit {
        index: usize,
    },
    Declaration(L4gDeclaredName),
    Reference(ReferenceEvent),
    AliasDeclaration(AliasDeclarationEvent),
    FieldUse(FieldUseEvent),
    TableAccess(TableAccessEvent),
    TableWrite(TableWriteEvent),
    Label {
        name: String,
        range: TextRange,
    },
    Call(CallEvent),
    FunctionCall(FunctionCallEvent),
    Command(CommandEvent),
    Transaction(TransactionEvent),
    Execsql(ExecsqlEvent),
    Assignment(AssignmentEvent),
    Return {
        range: TextRange,
        names: Vec<String>,
    },
}

/// Extracts the events of every unit.
pub(crate) fn extract_events(units: &[L4gUnit]) -> Vec<SemanticEvent> {
    let mut walker = Walker::default();
    for (index, unit) in units.iter().enumerate() {
        walker.events.push(SemanticEvent::EnterUnit { index });
        walker.events.extend(
            unit.declared_names()
                .into_iter()
                .map(SemanticEvent::Declaration),
        );
        for root in unit.roots() {
            walker.walk(&root);
        }
        walker.events.push(SemanticEvent::ExitUnit { index });
    }
    walker.events
}

#[derive(Default)]
struct Walker {
    events: Vec<SemanticEvent>,
    /// Class references that are the alias of their statement: a field written with one is not a field use.
    heads: FxHashSet<TextRange>,
    /// The range of the last `Link` statement entered: the keys after its `With` are not field reads. Links do not nest.
    link: Option<TextRange>,
}

impl Walker {
    fn walk(&mut self, root: &L4gSyntaxNode) {
        for node in root.descendants() {
            self.enter(&node);
        }
    }

    fn enter(&mut self, node: &L4gSyntaxNode) {
        let kind = node.kind();
        let range = node.text_trimmed_range();
        if let Some(callee) = callee_of(node) {
            let names = names_in_call_arguments(node);
            self.events
                .push(SemanticEvent::Call(CallEvent { callee, names }));
        }
        match kind {
            L4gSyntaxKind::L4G_LABEL_STATEMENT => {
                if let Some(label) =
                    biome_l4g_syntax::L4gLabelStatement::cast_ref(node).and_then(|l| l.label().ok())
                    && let Ok(token) = label.value_token()
                {
                    self.events.push(SemanticEvent::Label {
                        name: normalize_name(token.text_trimmed()),
                        range: token.text_trimmed_range(),
                    });
                }
            }
            L4gSyntaxKind::L4G_FILE_DECLARATION_STATEMENT => {
                if let Some(statement) = L4gFileDeclarationStatement::cast_ref(node) {
                    for declaration in statement.declarations() {
                        if let (Some(alias), Some(alias_range)) =
                            (declaration.alias, declaration.alias_range)
                        {
                            self.events.push(SemanticEvent::AliasDeclaration(
                                AliasDeclarationEvent {
                                    alias,
                                    range: alias_range,
                                    kind: AliasKind::File,
                                    table: declaration.table,
                                    linked: Vec::new(),
                                },
                            ));
                        }
                    }
                }
            }
            L4gSyntaxKind::L4G_DATABASE_STATEMENT => {
                if let Some(statement) = L4gDatabaseStatement::cast_ref(node) {
                    self.database_statement(&statement, range);
                }
            }
            L4gSyntaxKind::L4G_FOR_STATEMENT => {
                if let Some(statement) = L4gForStatement::cast_ref(node) {
                    self.for_statement(&statement, range);
                }
            }
            L4gSyntaxKind::L4G_ASSIGNMENT_STATEMENT => {
                if let Some(statement) = L4gAssignmentStatement::cast_ref(node) {
                    self.assignment(&statement, range);
                }
            }
            L4gSyntaxKind::L4G_COMMAND_STATEMENT => {
                if let Some(statement) = L4gCommandStatement::cast_ref(node) {
                    self.command(&statement, range);
                }
            }
            L4gSyntaxKind::L4G_RETURN_STATEMENT => {
                let names = biome_l4g_syntax::L4gReturnStatement::cast_ref(node)
                    .and_then(|r| r.value())
                    .map_or_default(|v| names_in(&v));
                self.events.push(SemanticEvent::Return { range, names });
            }
            // `End value` closes a Funprog or Fmethod and returns the value.
            L4gSyntaxKind::L4G_END_STATEMENT => {
                if let Some(value) =
                    biome_l4g_syntax::L4gEndStatement::cast_ref(node).and_then(|e| e.value())
                {
                    self.events.push(SemanticEvent::Return {
                        range,
                        names: names_in(&value),
                    });
                }
            }
            L4gSyntaxKind::L4G_CALL_EXPRESSION => {
                if let Some(call) = L4gCallExpression::cast_ref(node) {
                    self.function_call(&call, range);
                }
            }
            L4gSyntaxKind::L4G_NAME_REFERENCE => {
                if let Some(name) = L4gNameReference::cast_ref(node) {
                    self.name_reference(&name, range);
                }
            }
            L4gSyntaxKind::L4G_FIELD_REFERENCE => {
                if let Some(field) = L4gFieldReference::cast_ref(node) {
                    self.field_reference(&field, range);
                }
            }
            L4gSyntaxKind::L4G_WITH_ASSIGNMENT => {
                self.with_assignment(node, range);
            }
            _ => {}
        }
    }

    fn database_statement(&mut self, statement: &L4gDatabaseStatement, range: TextRange) {
        let alias = statement.alias();
        let Some(verb) = statement.verb_kind() else {
            return;
        };
        if let Some(head) = statement.head() {
            self.heads.insert(head.syntax().text_trimmed_range());
        }
        let access = verb.access();
        match verb {
            L4gDatabaseVerb::Link => {
                self.link = Some(range);
                if let Some(class) = statement.clauses().as_targets().first()
                    && let Some(alias) = class.table_alias()
                {
                    self.events
                        .push(SemanticEvent::AliasDeclaration(AliasDeclarationEvent {
                            alias,
                            range: class.syntax().text_trimmed_range(),
                            kind: AliasKind::Link,
                            table: None,
                            linked: statement.linked_aliases(),
                        }));
                }
            }
            L4gDatabaseVerb::Execsql => {
                self.events.push(SemanticEvent::Execsql(execsql_event(
                    ExecsqlKind::Execsql,
                    range,
                    &statement.clauses(),
                )));
                self.result_alias(&statement.clauses());
            }
            L4gDatabaseVerb::Trbegin | L4gDatabaseVerb::Commit | L4gDatabaseVerb::Rollback => {
                self.events
                    .push(SemanticEvent::Transaction(TransactionEvent { verb, range }));
            }
            _ => {
                if matches!(access, L4gTableAccess::Read | L4gTableAccess::Write) {
                    self.events
                        .push(SemanticEvent::TableAccess(TableAccessEvent {
                            alias,
                            verb: statement.verb().map_or_default(|t| {
                                t.text_trimmed().to_ascii_lowercase_cow().into_owned()
                            }),
                            access,
                            range,
                        }));
                }
            }
        }
    }

    fn result_alias(&mut self, clauses: &biome_l4g_syntax::L4gClauseList) {
        for class in clauses.as_targets() {
            if let Some(alias) = class.table_alias() {
                self.heads.insert(class.syntax().text_trimmed_range());
                self.events
                    .push(SemanticEvent::AliasDeclaration(AliasDeclarationEvent {
                        alias,
                        range: class.syntax().text_trimmed_range(),
                        kind: AliasKind::Result,
                        table: None,
                        linked: Vec::new(),
                    }));
            }
        }
    }

    fn for_statement(&mut self, statement: &L4gForStatement, range: TextRange) {
        let Ok(header) = statement.header() else {
            return;
        };
        match header {
            AnyL4gForHeader::L4gForKeyHeader(_) => {
                let head = statement.key_head();
                if let Some(head) = &head {
                    self.heads.insert(head.syntax().text_trimmed_range());
                }
                self.events
                    .push(SemanticEvent::TableAccess(TableAccessEvent {
                        alias: head.and_then(|h| h.table_alias()),
                        verb: "for".to_string(),
                        access: L4gTableAccess::Read,
                        range,
                    }));
            }
            AnyL4gForHeader::L4gForSqlHeader(h) => {
                let clauses = h.clauses();
                // The statement up to the end of its header: a finding on the query points at the loop's first line.
                let header = TextRange::new(range.start(), h.syntax().text_trimmed_range().end());
                self.events.push(SemanticEvent::Execsql(execsql_event(
                    ExecsqlKind::ForCursor,
                    header,
                    &clauses,
                )));
                self.result_alias(&clauses);
            }
            AnyL4gForHeader::L4gForIndexHeader(_) | AnyL4gForHeader::L4gForListHeader(_) => {}
        }
    }

    fn assignment(&mut self, statement: &L4gAssignmentStatement, range: TextRange) {
        let (Ok(target), Ok(value), Ok(operator)) =
            (statement.target(), statement.value(), statement.operator())
        else {
            return;
        };
        let element = matches!(target, AnyL4gExpression::L4gCallExpression(_));
        let target = assign_target(&target);
        let names = names_in(&value);
        if let AssignTarget::Field { alias, .. } | AssignTarget::Record { alias } = &target {
            self.events.push(SemanticEvent::TableWrite(TableWriteEvent {
                alias: Some(alias.clone()),
                range,
                names: names.clone(),
            }));
        }
        self.events.push(SemanticEvent::Assignment(AssignmentEvent {
            target,
            range,
            value,
            appends: operator.kind() == L4gSyntaxKind::PLUSEQ,
            element,
            names,
        }));
    }

    fn command(&mut self, statement: &L4gCommandStatement, range: TextRange) {
        let Ok(verb) = statement.verb() else {
            return;
        };
        let verb_text = verb.text_trimmed().to_ascii_lowercase_cow().into_owned();
        let mut names = Vec::new();
        for argument in statement.arguments().iter() {
            names.extend(names_in_node(argument.syntax()));
        }
        if crate::known::verb_in(crate::known::KEYED_WRITE_VERBS, &verb_text) {
            // `Deletebykey [ALIAS]KEY = x`: the alias at the left edge of the first argument.
            let head = statement
                .arguments()
                .iter()
                .find_map(|a| a.syntax().descendants().find_map(L4gClassReference::cast));
            if let Some(head) = head {
                self.heads.insert(head.syntax().text_trimmed_range());
                if let Some(alias) = head.table_alias() {
                    self.events
                        .push(SemanticEvent::TableAccess(TableAccessEvent {
                            alias: Some(alias),
                            verb: verb_text.clone(),
                            access: L4gTableAccess::Write,
                            range,
                        }));
                }
            }
        }
        self.events.push(SemanticEvent::Command(CommandEvent {
            verb: verb_text,
            range,
            names,
        }));
    }

    fn function_call(&mut self, call: &L4gCallExpression, range: TextRange) {
        let Ok(AnyL4gExpression::L4gNameReference(callee)) = call.callee() else {
            return;
        };
        let Ok(token) = callee.value_token() else {
            return;
        };
        let name = token.text_trimmed().to_ascii_lowercase_cow().into_owned();
        if !is_builtin_function(&name) {
            return;
        }
        let names = call.arguments().map_or_default(|a| {
            a.arguments()
                .iter()
                .flatten()
                .flat_map(|e| names_in(&e))
                .collect()
        });
        self.events
            .push(SemanticEvent::FunctionCall(FunctionCallEvent {
                name,
                range,
                names,
            }));
    }

    fn name_reference(&mut self, name: &L4gNameReference, range: TextRange) {
        let node = name.syntax();
        let Some(parent) = node.parent() else {
            return;
        };
        let first_child = parent.first_child().as_ref() == Some(node);
        match parent.kind() {
            // The subprogram of a call, the script of a `From`, a mask, the event and handler of an `Onevent` and
            // the class of a `NewInstance` are not variables.
            L4gSyntaxKind::L4G_CALL_STATEMENT
            | L4gSyntaxKind::L4G_FROM_CLAUSE
            | L4gSyntaxKind::L4G_MASK_DECLARATOR
            | L4gSyntaxKind::L4G_ON_EVENT_CALL_STATEMENT
            | L4gSyntaxKind::L4G_ON_EVENT_GOSUB_STATEMENT
            | L4gSyntaxKind::L4G_NEW_INSTANCE_EXPRESSION => return,
            // The class of `Local Instance OBJ Using CLASS`.
            L4gSyntaxKind::L4G_EXPRESSION_LIST => {
                if parent
                    .parent()
                    .filter(|clause| clause.kind() == L4gSyntaxKind::L4G_USING_CLAUSE)
                    .and_then(|clause| clause.parent())
                    .is_some_and(|owner| owner.kind() == L4gSyntaxKind::L4G_DECLARATOR)
                {
                    return;
                }
            }
            L4gSyntaxKind::L4G_WITH_ASSIGNMENT if first_child => return,
            // `MAX(I)` may be an array named like a built-in function: the name is kept, and dropped when it does not
            // resolve (see the model builder).
            _ => {}
        }
        let Ok(token) = name.value_token() else {
            return;
        };
        self.events.push(SemanticEvent::Reference(ReferenceEvent {
            name: normalize_name(token.text_trimmed()),
            range,
            access: access_of(node),
            context: context_of(node),
            scope_code: None,
        }));
    }

    fn field_reference(&mut self, field: &L4gFieldReference, range: TextRange) {
        let Some(kind) = field.class_kind() else {
            return;
        };
        let Some(name) = field.field_name() else {
            return;
        };
        let field_range = field.field_range().unwrap_or(range);
        let access = access_of(field.syntax());
        match kind {
            L4gClassKind::Scope => {
                let code = field
                    .class()
                    .ok()
                    .and_then(|c| c.alias_name())
                    .and_then(|n| n.chars().next());
                self.events.push(SemanticEvent::Reference(ReferenceEvent {
                    name,
                    range: field_range,
                    access,
                    context: context_of(field.syntax()),
                    scope_code: code,
                }));
            }
            L4gClassKind::File | L4gClassKind::Alias => {
                let class_range = field.class().ok().map(|c| c.syntax().text_trimmed_range());
                let is_head = class_range.is_some_and(|r| self.heads.contains(&r));
                let in_link = self.link.is_some_and(|l| l.contains_range(range));
                if is_head || in_link {
                    return;
                }
                if let Some(alias) = field.table_alias() {
                    self.events.push(SemanticEvent::FieldUse(FieldUseEvent {
                        owner: FieldOwner::Alias(alias),
                        field: name,
                        range,
                        access,
                    }));
                }
            }
            L4gClassKind::Mask => {
                if let Some(mask) = field.class().ok().and_then(|c| c.mask_name()) {
                    self.events.push(SemanticEvent::FieldUse(FieldUseEvent {
                        owner: FieldOwner::Mask(mask),
                        field: name,
                        range,
                        access,
                    }));
                }
            }
            L4gClassKind::Other => {}
        }
    }

    /// `Update [A] With COLUMN = VALUE`: the names the value reads reach the table.
    fn with_assignment(&mut self, node: &L4gSyntaxNode, range: TextRange) {
        let Some(statement) = node.ancestors().find_map(L4gDatabaseStatement::cast) else {
            return;
        };
        let writes = statement
            .verb_kind()
            .is_some_and(|v| v.access() == L4gTableAccess::Write);
        if !writes {
            return;
        }
        let names = biome_l4g_syntax::L4gWithAssignment::cast_ref(node)
            .and_then(|w| w.value().ok())
            .map_or_default(|v| names_in(&v));
        self.events.push(SemanticEvent::TableWrite(TableWriteEvent {
            alias: statement.alias(),
            range,
            names,
        }));
    }
}

fn execsql_event(
    kind: ExecsqlKind,
    range: TextRange,
    clauses: &biome_l4g_syntax::L4gClauseList,
) -> ExecsqlEvent {
    let sql = clauses.sql_clause().and_then(|c| c.value().ok());
    let from = clauses.from_clause().and_then(|c| match c.value().ok()? {
        AnyL4gExpression::L4gStringLiteralExpression(s) => s.value(),
        _ => None,
    });
    ExecsqlEvent {
        kind,
        range,
        sql,
        from,
    }
}

fn assign_target(target: &AnyL4gExpression) -> AssignTarget {
    match target {
        AnyL4gExpression::L4gNameReference(n) => n.value_token().map_or(AssignTarget::Other, |t| {
            AssignTarget::Variable(normalize_name(t.text_trimmed()))
        }),
        AnyL4gExpression::L4gCallExpression(c) => match c.callee() {
            Ok(callee) => match assign_target(&callee) {
                AssignTarget::Variable(name) => AssignTarget::Variable(name),
                _ => AssignTarget::Other,
            },
            Err(_) => AssignTarget::Other,
        },
        AnyL4gExpression::L4gFieldReference(f) => {
            let (Some(kind), Some(field)) = (f.class_kind(), f.field_name()) else {
                return AssignTarget::Other;
            };
            match kind {
                L4gClassKind::Scope => AssignTarget::Variable(field),
                L4gClassKind::File | L4gClassKind::Alias => {
                    f.table_alias()
                        .map_or(AssignTarget::Other, |alias| AssignTarget::Field {
                            alias,
                            field,
                        })
                }
                L4gClassKind::Mask => {
                    f.class()
                        .ok()
                        .and_then(|c| c.mask_name())
                        .map_or(AssignTarget::Other, |mask| AssignTarget::MaskField {
                            mask,
                            field,
                        })
                }
                L4gClassKind::Other => AssignTarget::Other,
            }
        }
        AnyL4gExpression::L4gClassReference(c) => c
            .table_alias()
            .map_or(AssignTarget::Other, |alias| AssignTarget::Record { alias }),
        _ => AssignTarget::Other,
    }
}

/// The names read by the arguments of a call or jump node: `(a, b)`, or `With a, b` after a `Call`.
fn names_in_call_arguments(node: &L4gSyntaxNode) -> Vec<String> {
    node.children()
        .filter(|c| {
            matches!(
                c.kind(),
                L4gSyntaxKind::L4G_ARGUMENTS | L4gSyntaxKind::L4G_CALL_WITH_CLAUSE
            )
        })
        .flat_map(|c| names_in_node(&c))
        .collect()
}

/// How the node is used: written when it is the base of an assignment target or a `For` variable.
fn access_of(node: &L4gSyntaxNode) -> Access {
    let mut current = node.clone();
    loop {
        let Some(parent) = current.parent() else {
            return Access::Read;
        };
        let is_first = parent.first_child().as_ref() == Some(&current);
        match parent.kind() {
            L4gSyntaxKind::L4G_ASSIGNMENT_STATEMENT => {
                if !is_first {
                    return Access::Read;
                }
                let compound = L4gAssignmentStatement::cast(parent)
                    .and_then(|s| s.operator().ok())
                    .is_some_and(|op| op.kind() != L4gSyntaxKind::EQ);
                return if compound {
                    Access::ReadWrite
                } else {
                    Access::Write
                };
            }
            L4gSyntaxKind::L4G_CALL_EXPRESSION if is_first => current = parent,
            L4gSyntaxKind::L4G_FOR_INDEX_HEADER | L4gSyntaxKind::L4G_FOR_LIST_HEADER => {
                return if is_first {
                    Access::Write
                } else {
                    Access::Read
                };
            }
            _ => return Access::Read,
        }
    }
}

/// Where a name sits: in a database clause, in a command, or elsewhere.
fn context_of(node: &L4gSyntaxNode) -> RefContext {
    let mut in_clause = false;
    for ancestor in node.ancestors().skip(1) {
        match ancestor.kind() {
            L4gSyntaxKind::L4G_WHERE_CLAUSE
            | L4gSyntaxKind::L4G_WITH_CLAUSE
            | L4gSyntaxKind::L4G_ORDER_BY_CLAUSE
            | L4gSyntaxKind::L4G_ORDER_BY_KEY_CLAUSE
            | L4gSyntaxKind::L4G_ORDER_BY_PARTS_CLAUSE
            | L4gSyntaxKind::L4G_ORDER_WITH_CLAUSE => in_clause = true,
            L4gSyntaxKind::L4G_COMMAND_STATEMENT => return RefContext::Command,
            L4gSyntaxKind::L4G_DATABASE_STATEMENT
            | L4gSyntaxKind::L4G_FILE_DECLARATION_STATEMENT
            | L4gSyntaxKind::L4G_FOR_KEY_HEADER
            | L4gSyntaxKind::L4G_FOR_SQL_HEADER
            | L4gSyntaxKind::L4G_LOCK_STATEMENT => {
                return if in_clause {
                    RefContext::DatabaseClause
                } else {
                    RefContext::Normal
                };
            }
            L4gSyntaxKind::L4G_STATEMENT_LIST => break,
            _ => {}
        }
    }
    RefContext::Normal
}
