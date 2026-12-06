//! Ordered statements of a script, tied to the events of the semantic model.
//!
//! The rules about transactions, status checks, handlers and reads look at what happens in source order inside one
//! program unit, a few statements ahead. [`Flow`] lists the statements (and the `Elsif`, `Else`, `When` and `Default`
//! clauses) of the script in source order, and hangs each event of the model on the statement it belongs to. It is not a
//! control-flow graph: a rule that needs one must say so.
//!
//! A unit here is a program unit (`Subprog`, `Funprog`, ...) with everything inside it, labels included, or the main
//! body. That is coarser than the model's entry units, which split label bodies out.

use biome_l4g_semantic::SemanticModel;
use biome_l4g_semantic::events::{
    AssignTarget, ExecsqlKind, FieldOwner, SemanticEvent, TableAccessEvent,
};
use biome_l4g_syntax::syntax_ext::{L4gDatabaseVerb, L4gTableAccess};
use biome_l4g_syntax::{
    AnyL4gStatement, L4gFieldReference, L4gForStatement, L4gNameReference, L4gSyntaxKind,
    L4gSyntaxNode, L4gSyntaxToken,
};
use biome_rowan::{AstNode, TextRange, WalkEvent};

/// A statement or a clause, with what the model knows about it.
pub(crate) struct Entry {
    pub node: L4gSyntaxNode,
    pub kind: L4gSyntaxKind,
    pub range: TextRange,
    /// The program unit the entry sits in, an index of [`Flow::unit_names`]; `0` is the main body.
    pub unit: usize,
    /// The enclosing entry.
    pub parent: Option<usize>,
    /// `true` when the entry's own tokens (its header, not its body) name `fstat`.
    pub mentions_fstat: bool,
    /// The names its own tokens read, upper case.
    pub names: Vec<String>,
    /// The entry's own tokens (header, not body), in source order, string literals included.
    pub tokens: Vec<L4gSyntaxToken>,
    /// Indexes into [`SemanticModel::events`] of the events that belong to the entry.
    pub events: Vec<usize>,
}

pub(crate) struct Flow {
    model: SemanticModel,
    pub entries: Vec<Entry>,
    /// The name of each unit; `None` for the main body.
    pub unit_names: Vec<Option<String>>,
}

fn is_entry(node: &L4gSyntaxNode) -> bool {
    match node.kind() {
        L4gSyntaxKind::L4G_STATEMENT_SEPARATOR | L4gSyntaxKind::L4G_BOGUS_STATEMENT => false,
        // A block only groups statements: its label or `Trbegin`, its body and its `Commit` are entries in their own
        // right, in source order.
        L4gSyntaxKind::L4G_LABEL_BLOCK | L4gSyntaxKind::L4G_TRANSACTION_BLOCK => false,
        L4gSyntaxKind::L4G_ELSIF_CLAUSE
        | L4gSyntaxKind::L4G_ELSE_CLAUSE
        | L4gSyntaxKind::L4G_WHEN_CLAUSE
        | L4gSyntaxKind::L4G_WHEN_DEFAULT_CLAUSE => true,
        // The `End` that closes a program unit is part of the unit, not a statement in it.
        L4gSyntaxKind::L4G_END_STATEMENT => node
            .parent()
            .is_none_or(|p| p.kind() != L4gSyntaxKind::L4G_SUBPROG_STATEMENT),
        kind => AnyL4gStatement::can_cast(kind),
    }
}

/// The range an event covers, for the events that have one.
fn event_range(event: &SemanticEvent) -> Option<TextRange> {
    Some(match event {
        SemanticEvent::Reference(e) => e.range,
        SemanticEvent::AliasDeclaration(e) => e.range,
        SemanticEvent::Label { range, .. } | SemanticEvent::Return { range, .. } => *range,
        SemanticEvent::FieldUse(e) => e.range,
        SemanticEvent::TableAccess(e) => e.range,
        SemanticEvent::TableWrite(e) => e.range,
        SemanticEvent::Call(e) => e.callee.range,
        SemanticEvent::FunctionCall(e) => e.range,
        SemanticEvent::Command(e) => e.range,
        SemanticEvent::Transaction(e) => e.range,
        SemanticEvent::Execsql(e) => e.range,
        SemanticEvent::Assignment(e) => e.range,
        _ => return None,
    })
}

fn names_fstat(node: &L4gSyntaxNode) -> bool {
    L4gNameReference::cast_ref(node)
        .and_then(|r| r.value_token().ok())
        .is_some_and(|t| t.text_trimmed().eq_ignore_ascii_case("fstat"))
        || L4gFieldReference::cast_ref(node)
            .and_then(|f| f.field_name())
            .is_some_and(|f| f == "FSTAT")
}

impl Flow {
    pub fn new(model: &SemanticModel) -> Self {
        let mut entries: Vec<Entry> = Vec::new();
        let mut unit_names: Vec<Option<String>> = vec![None];
        let mut stack: Vec<usize> = Vec::new();
        let mut units: Vec<usize> = vec![0];
        for event in model.root().syntax().preorder() {
            match event {
                WalkEvent::Enter(node) => {
                    if is_entry(&node) {
                        if node.kind() == L4gSyntaxKind::L4G_SUBPROG_STATEMENT {
                            unit_names.push(
                                biome_l4g_syntax::L4gSubprogStatement::cast_ref(&node)
                                    .and_then(|s| s.name_text()),
                            );
                            units.push(unit_names.len() - 1);
                        }
                        stack.push(entries.len());
                        entries.push(Entry {
                            kind: node.kind(),
                            range: node.text_trimmed_range(),
                            unit: units.last().copied().unwrap_or(0),
                            parent: stack.iter().rev().nth(1).copied(),
                            mentions_fstat: false,
                            names: Vec::new(),
                            tokens: Vec::new(),
                            events: Vec::new(),
                            node: node.clone(),
                        });
                    }
                    if let Some(&owner) = stack.last() {
                        for token in node.children_with_tokens().filter_map(|c| c.into_token()) {
                            if !token.text_trimmed().trim().is_empty() {
                                entries[owner].tokens.push(token);
                            }
                        }
                    }
                    if !is_entry(&node)
                        && let Some(&owner) = stack.last()
                    {
                        if names_fstat(&node) {
                            entries[owner].mentions_fstat = true;
                        }
                        if let Some(name) = L4gNameReference::cast_ref(&node)
                            .and_then(|r| r.value_token().ok())
                            .map(|t| t.text_trimmed().to_ascii_uppercase())
                        {
                            entries[owner].names.push(name);
                        }
                    }
                }
                WalkEvent::Leave(node) => {
                    if is_entry(&node) {
                        stack.pop();
                        if node.kind() == L4gSyntaxKind::L4G_SUBPROG_STATEMENT {
                            units.pop();
                        }
                    }
                }
            }
        }
        let mut flow = Self {
            model: model.clone(),
            entries,
            unit_names,
        };
        flow.attach_events();
        flow
    }

    /// The deepest entry whose range holds `range`.
    pub fn entry_containing(&self, range: TextRange) -> Option<usize> {
        let after = self
            .entries
            .partition_point(|e| e.range.start() <= range.start());
        let mut candidate = after.checked_sub(1)?;
        loop {
            if self.entries[candidate].range.contains_range(range) {
                return Some(candidate);
            }
            candidate = self.entries[candidate].parent?;
        }
    }

    fn attach_events(&mut self) {
        let model = self.model.clone();
        for (index, event) in model.events().iter().enumerate() {
            let Some(range) = event_range(event) else {
                continue;
            };
            if let Some(entry) = self.entry_containing(range) {
                self.entries[entry].events.push(index);
            }
        }
    }

    /// The events of an entry.
    pub fn events_of(&self, entry: usize) -> impl Iterator<Item = &SemanticEvent> {
        self.entries[entry]
            .events
            .iter()
            .map(|&i| &self.model.events()[i])
    }

    /// The table accesses of an entry that carry `access`.
    pub fn table_accesses(
        &self,
        entry: usize,
        access: L4gTableAccess,
    ) -> impl Iterator<Item = &TableAccessEvent> {
        self.events_of(entry).filter_map(move |e| match e {
            SemanticEvent::TableAccess(t)
                if t.access == access && t.range == self.entries[entry].range =>
            {
                Some(t)
            }
            _ => None,
        })
    }

    /// The alias of the keyed read (`Read`, `Readlock`, `Look`) the entry is.
    pub fn read_alias(&self, entry: usize) -> Option<&str> {
        self.table_accesses(entry, L4gTableAccess::Read)
            .find(|t| matches!(t.verb.as_str(), "read" | "readlock" | "look"))
            .and_then(|t| t.alias.as_deref())
    }

    /// `true` when the entry is a statement that writes a table.
    pub fn writes_table(&self, entry: usize) -> bool {
        self.table_accesses(entry, L4gTableAccess::Write)
            .next()
            .is_some()
    }

    /// `true` when the entry is a `For` over the key of `alias`.
    pub fn is_for_over(&self, entry: usize, alias: &str) -> bool {
        L4gForStatement::cast_ref(&self.entries[entry].node)
            .and_then(|f| f.key_alias())
            .is_some_and(|a| a.eq_ignore_ascii_case(alias))
    }

    /// `true` when the entry sits in the body of a `For` over the key of `alias`.
    pub fn in_for_over(&self, entry: usize, alias: &str) -> bool {
        self.ancestors(entry).any(|a| self.is_for_over(a, alias))
    }

    /// The enclosing entries, innermost first.
    pub fn ancestors(&self, entry: usize) -> impl Iterator<Item = usize> {
        std::iter::successors(self.entries[entry].parent, |&i| self.entries[i].parent)
    }

    /// `true` when the entry sits in a `For`, `While` or `Repeat` body.
    pub fn in_loop(&self, entry: usize) -> bool {
        self.ancestors(entry).any(|a| {
            matches!(
                self.entries[a].kind,
                L4gSyntaxKind::L4G_FOR_STATEMENT
                    | L4gSyntaxKind::L4G_WHILE_STATEMENT
                    | L4gSyntaxKind::L4G_REPEAT_STATEMENT
            )
        })
    }

    /// The ranges of the fields of `alias` that the entry reads.
    pub fn field_reads(&self, entry: usize, alias: &str) -> Vec<TextRange> {
        self.events_of(entry)
            .filter_map(|e| match e {
                SemanticEvent::FieldUse(f)
                    if f.access.reads()
                        && matches!(&f.owner, FieldOwner::Alias(a) if a.eq_ignore_ascii_case(alias)) =>
                {
                    Some(f.range)
                }
                _ => None,
            })
            .collect()
    }

    /// The verb of a command statement the entry is, lower case.
    pub fn command_verb(&self, entry: usize) -> Option<&str> {
        self.events_of(entry).find_map(|e| match e {
            SemanticEvent::Command(c) if c.range == self.entries[entry].range => {
                Some(c.verb.as_str())
            }
            _ => None,
        })
    }

    /// The transaction verb of the entry, when it is a `Trbegin`, `Commit` or `Rollback`.
    pub fn transaction_verb(&self, entry: usize) -> Option<L4gDatabaseVerb> {
        self.events_of(entry).find_map(|e| match e {
            SemanticEvent::Transaction(t) if t.range == self.entries[entry].range => Some(t.verb),
            _ => None,
        })
    }

    /// `true` when the entry is an `Execsql` statement whose assembled text writes.
    pub fn execsql_writes(&self, entry: usize) -> bool {
        self.events_of(entry).any(|e| match e {
            SemanticEvent::Execsql(x) if x.kind == ExecsqlKind::Execsql => self
                .model
                .sql_statement_at(x.range)
                .is_some_and(|s| s.facts.writes == Some(true)),
            _ => false,
        })
    }

    /// The variable an assignment entry writes, upper case.
    pub fn assigned_variable(&self, entry: usize) -> Option<&str> {
        self.events_of(entry).find_map(|e| match e {
            SemanticEvent::Assignment(a) if a.range == self.entries[entry].range => match &a.target
            {
                AssignTarget::Variable(name) => Some(name.as_str()),
                _ => None,
            },
            _ => None,
        })
    }
}
