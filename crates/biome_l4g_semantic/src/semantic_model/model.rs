use super::visibility::Visibility;
use super::{Binding, BindingScope, Reference, ReferenceId};
use crate::assembly::SqlStatement;
use crate::calls::L4gCallee;
#[cfg(test)]
use crate::calls::UnitIndex;
use crate::events::{AliasKind, SemanticEvent};
use crate::sql::SqlToken;
use crate::taint::Taint;
use crate::units::{L4gUnit, L4gUnitKind};
use biome_l4g_syntax::L4gRoot;
use biome_l4g_syntax::syntax_ext::{L4gTableAccess, L4gTableName};
use biome_rowan::{TextRange, TextSize};
use rustc_hash::FxHashMap;
use std::cell::OnceCell;
use std::ops::Range;
use std::rc::Rc;
#[cfg(test)]
use {crate::calls::L4gCallScript, biome_l4g_syntax::syntax_ext::normalize_name};

/// The index of a unit in [`SemanticModel::units`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitId(pub usize);

/// What the model knows about a unit besides its syntax.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UnitInfo {
    /// The unit's events: a range in [`SemanticModel::events`].
    pub events: Range<usize>,
}

/// The tables behind an alias. A `Link` alias combines several.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TableSet {
    /// Upper case, in the order written, without duplicates.
    pub tables: Vec<String>,
    /// `true` for `Local File = EXPRESSION [ALIAS]`: the table is known only at run time.
    pub dynamic: bool,
}

/// An alias as declared: `Local File TABLE [ALIAS]`, `Link ... As [ALIAS]` or `... As [ALIAS]` on a query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alias {
    /// Upper case.
    pub name: String,
    pub kind: AliasKind,
    pub range: TextRange,
    pub unit: UnitId,
    /// The table of a file declaration.
    pub table: Option<L4gTableName>,
    /// The aliases a `Link` combines.
    pub linked: Vec<String>,
    /// The tables the declaration names: the table of a file declaration, or the tables of the aliases a `Link`
    /// combines as they stand where the link is written. `None` for a dynamic table and for a result alias.
    pub resolved: Option<TableSet>,
}

/// A statement that reads or writes the table of an alias.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableAccessRecord {
    pub alias: Option<String>,
    /// The tables behind the alias at this statement (see [`SemanticModel::alias_at`]); `None` when no declaration
    /// in scope names a table.
    pub table: Option<TableSet>,
    /// The verb as written, lower case.
    pub verb: String,
    pub access: L4gTableAccess,
    pub range: TextRange,
    pub unit: UnitId,
}

/// A label where it is declared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelRecord {
    /// Upper case, without `$`.
    pub name: String,
    pub range: TextRange,
    pub unit: UnitId,
    /// The program unit that owns the label, `None` for a label outside every program unit.
    pub parent: Option<UnitId>,
}

/// A call or jump.
#[derive(Debug, Clone)]
pub struct CallRecord {
    pub callee: L4gCallee,
    /// The identifiers the arguments read.
    pub names: Vec<String>,
    pub unit: UnitId,
}

/// Per name, per component (see [`Visibility`]), the references in the component's shared labels that resolve to a
/// program unit's binding of the name.
pub(super) type SharedReads = FxHashMap<String, FxHashMap<usize, SharedGroup>>;

/// The references to one name in the shared labels of one component.
#[derive(Debug, Default)]
pub(super) struct SharedGroup {
    pub references: Vec<ReferenceId>,
    /// `true` when any of them reads the name.
    pub reads: bool,
}

pub(super) struct SemanticModelData {
    pub root: L4gRoot,
    pub units: Vec<L4gUnit>,
    #[cfg(test)]
    pub unit_index: UnitIndex,
    pub unit_info: Vec<UnitInfo>,
    pub events: Vec<SemanticEvent>,
    pub bindings: Vec<Binding>,
    pub references: Vec<Reference>,
    pub shared_reads: SharedReads,
    pub aliases: Vec<Alias>,
    pub alias_index: AliasIndex,
    pub table_accesses: Vec<TableAccessRecord>,
    pub labels: Vec<LabelRecord>,
    /// In event order, so the calls of one unit are adjacent and units come in order.
    pub calls: Vec<CallRecord>,
    pub visibility: Visibility,
    pub sql: Vec<SqlStatement>,
    /// Only statements containing comments need a separate token slice.
    pub sql_code: OnceCell<Vec<Option<Box<[SqlToken]>>>>,
    /// The indexes of [`Self::sql`] sorted by the start of the statement.
    pub sql_by_start: Vec<usize>,
    pub taint: Taint,
}

/// The semantic model of one script. Cloning is cheap.
///
/// The model sits behind `Rc`, not `Arc` as in the JavaScript, CSS and GraphQL models: it holds the script's syntax tree
/// and the syntax nodes of every unit, and rowan nodes are not `Send`, so an `Arc` would not make the model movable
/// between threads. A rule that needs another thread must copy the facts it needs out of the model.
#[derive(Clone)]
pub struct SemanticModel {
    data: Rc<SemanticModelData>,
}

/// The declarations of one scope that bind one alias name.
#[derive(Debug, Default)]
struct AliasGroup {
    /// In event order.
    in_order: Vec<usize>,
    /// Sorted by position in the source.
    by_start: Vec<usize>,
}

impl AliasGroup {
    /// The declaration nearest before `offset`.
    fn nearest_earlier(&self, aliases: &[Alias], offset: TextSize) -> Option<usize> {
        let after = self
            .by_start
            .partition_point(|&i| aliases[i].range.start() <= offset);
        after.checked_sub(1).map(|i| self.by_start[i])
    }

    /// The declaration written last.
    fn last(&self) -> Option<usize> {
        self.by_start.last().copied()
    }

    /// The declaration met first.
    fn first(&self) -> Option<usize> {
        self.in_order.first().copied()
    }
}

/// The alias declarations (file declarations with a table, and links) by name and scope, for [`AliasIndex::find`].
#[derive(Debug, Default)]
pub(super) struct AliasIndex {
    /// Per name, per owning program unit (a label inside one shares it).
    owned: FxHashMap<String, FxHashMap<usize, AliasGroup>>,
    /// Per name, per component (see [`Visibility`]), the declarations of the component's program units.
    shared: FxHashMap<String, FxHashMap<usize, AliasGroup>>,
    /// Per name, the declarations of the main body and of the labels outside every program unit.
    script: FxHashMap<String, AliasGroup>,
}

impl AliasIndex {
    pub(super) fn new(units: &[L4gUnit], aliases: &[Alias], visibility: &Visibility) -> Self {
        let mut index = Self::default();
        for (position, alias) in aliases.iter().enumerate() {
            // `Default File [ALIAS]` names an alias without a table: it declares nothing and must not shadow the
            // declaration.
            let declares = match alias.kind {
                AliasKind::File => alias.table.is_some(),
                AliasKind::Link => true,
                AliasKind::Result => false,
            };
            if !declares {
                continue;
            }
            let owner = units[alias.unit.0].owner(alias.unit.0);
            let add = |map: &mut FxHashMap<String, FxHashMap<usize, AliasGroup>>, key| {
                map.entry(alias.name.clone())
                    .or_default()
                    .entry(key)
                    .or_default()
                    .in_order
                    .push(position);
            };
            add(&mut index.owned, owner);
            let unit = &units[owner];
            if unit.kind.is_program() {
                add(&mut index.shared, visibility.component(owner));
            } else if unit.kind == L4gUnitKind::Main
                || (unit.kind == L4gUnitKind::Label && unit.parent.is_none())
            {
                index
                    .script
                    .entry(alias.name.clone())
                    .or_default()
                    .in_order
                    .push(position);
            }
        }
        let groups = index
            .owned
            .values_mut()
            .chain(index.shared.values_mut())
            .flat_map(FxHashMap::values_mut)
            .chain(index.script.values_mut());
        for group in groups {
            group.by_start.clone_from(&group.in_order);
            group.by_start.sort_by_key(|&i| aliases[i].range.start());
        }
        index
    }

    /// The index of the alias declaration (a file declaration or a link) that `name` (upper case) names at `offset` in
    /// `unit`.
    ///
    /// The nearest earlier declaration in the unit's own program unit wins (a label inside a program unit shares it);
    /// then, for a label that shares the scope of program units, the last declaration in them; then the script scope,
    /// the main body and the labels outside every program unit, nearest earlier first; and last, a declaration further
    /// down the unit's own scope, because a label body may read a name its owner declares after the label.
    pub(super) fn find(
        &self,
        aliases: &[Alias],
        units: &[L4gUnit],
        visibility: &Visibility,
        unit: usize,
        offset: TextSize,
        name: &str,
    ) -> Option<usize> {
        let owned = self.owned.get(name);
        let in_unit = |owner: usize| owned.and_then(|o| o.get(&owner));
        let owner = units[unit].owner(unit);
        in_unit(owner)
            .and_then(|g| g.nearest_earlier(aliases, offset))
            .or_else(|| {
                let component = visibility.shared(units, unit)?;
                self.shared.get(name)?.get(&component)?.last()
            })
            .or_else(|| {
                let script = self.script.get(name)?;
                script
                    .nearest_earlier(aliases, offset)
                    .or_else(|| script.first())
            })
            .or_else(|| in_unit(owner)?.first())
    }
}

impl SemanticModel {
    pub(super) fn from_data(data: SemanticModelData) -> Self {
        Self {
            data: Rc::new(data),
        }
    }

    /// The root of the script the model describes.
    pub fn root(&self) -> &L4gRoot {
        &self.data.root
    }

    /// The entry units, main body first.
    pub fn units(&self) -> &[L4gUnit] {
        &self.data.units
    }

    /// Every event, unit by unit.
    pub fn events(&self) -> &[SemanticEvent] {
        &self.data.events
    }

    /// The events of one unit, in order.
    pub fn unit_events(&self, unit: UnitId) -> &[SemanticEvent] {
        &self.data.events[self.data.unit_info[unit.0].events.clone()]
    }

    pub fn bindings(&self) -> &[Binding] {
        &self.data.bindings
    }

    pub fn references(&self) -> &[Reference] {
        &self.data.references
    }

    pub fn reference(&self, id: ReferenceId) -> &Reference {
        &self.data.references[id.0]
    }

    /// The references that use a binding: those resolved in its own scope and, for a name of a program unit, those in
    /// the labels that share the unit's scope (see `Visibility`).
    pub fn references_of<'a>(
        &'a self,
        binding: &'a Binding,
    ) -> impl Iterator<Item = &'a Reference> {
        binding
            .references
            .iter()
            .chain(self.shared_references_of(binding))
            .map(|id| &self.data.references[id.0])
    }

    /// The references in the labels that share the scope of the binding's program unit (see `Visibility`). Every binding
    /// of the name in those program units gets the same slice, so a rule that looks at each reference can do so once per
    /// slice.
    pub fn shared_references_of(&self, binding: &Binding) -> &[ReferenceId] {
        self.shared_group(binding)
            .map_or(&[], |group| group.references.as_slice())
    }

    fn shared_group(&self, binding: &Binding) -> Option<&SharedGroup> {
        if binding.scope != BindingScope::Unit {
            return None;
        }
        let owner = self.data.units[binding.unit.0].owner(binding.unit.0);
        let component = self.data.visibility.component(owner);
        self.data.shared_reads.get(&binding.name)?.get(&component)
    }

    /// `true` for a unit that runs in the scope of whoever enters the script: the main body, and a label outside every
    /// program unit that no program unit of the script reaches (a supervisor action such as `$OUVRE`, or a label another
    /// script enters with `Gosub LABEL From SCRIPT`). The caller's locals are visible there and are not in the model.
    pub fn runs_in_caller_scope(&self, unit: UnitId) -> bool {
        self.data
            .visibility
            .in_caller_scope(&self.data.units, unit.0)
    }

    /// The group of units that share names through local jumps (see `Visibility`): a program unit with its labels and
    /// the top-level labels they reach. Two units of one group see each other's names.
    pub fn scope_group(&self, unit: UnitId) -> usize {
        let owner = self.data.units[unit.0].owner(unit.0);
        self.data.visibility.component(owner)
    }

    /// `true` when nothing reads the binding after it is declared.
    pub fn is_unread(&self, binding: &Binding) -> bool {
        !binding
            .references
            .iter()
            .any(|r| self.data.references[r.0].access.reads())
            && !self.shared_group(binding).is_some_and(|group| group.reads)
    }

    /// Every alias declaration, in source order.
    pub fn aliases(&self) -> &[Alias] {
        &self.data.aliases
    }

    /// The alias declaration (a `Local File` line or a `Link`) that `alias` (any case) names for a statement at `offset`
    /// in `unit`: the nearest earlier declaration in the unit's program unit (a label inside one shares it), then the
    /// program units whose scope a label shares, then the main body and the top-level labels. An alias declared in
    /// another program unit is not found.
    pub fn alias_at(&self, unit: UnitId, offset: TextSize, alias: &str) -> Option<&Alias> {
        let name = alias.to_ascii_uppercase();
        self.data
            .alias_index
            .find(
                &self.data.aliases,
                &self.data.units,
                &self.data.visibility,
                unit.0,
                offset,
                &name,
            )
            .map(|index| &self.data.aliases[index])
    }

    /// Every statement that reads or writes a table through an alias.
    pub fn table_accesses(&self) -> &[TableAccessRecord] {
        &self.data.table_accesses
    }

    pub fn labels(&self) -> &[LabelRecord] {
        &self.data.labels
    }

    pub fn calls(&self) -> &[CallRecord] {
        &self.data.calls
    }

    /// The SQL text of every `Execsql` and `For ... Sql` statement, in event order.
    pub fn sql_statements(&self) -> &[SqlStatement] {
        &self.data.sql
    }

    /// Statements with their significant tokens, shared by all SQL rules.
    pub fn sql_with_tokens(&self) -> impl Iterator<Item = (&SqlStatement, &[SqlToken])> {
        let statements = self.sql_statements();
        let code = self.data.sql_code.get_or_init(|| {
            statements
                .iter()
                .map(|s| match s.tokens.significant() {
                    std::borrow::Cow::Borrowed(_) => None,
                    std::borrow::Cow::Owned(tokens) => Some(tokens.into_boxed_slice()),
                })
                .collect()
        });
        statements
            .iter()
            .zip(code)
            .map(|(s, filtered)| (s, filtered.as_deref().unwrap_or(&s.tokens.tokens)))
    }

    /// The SQL of the `Execsql` or `For ... Sql` statement at `range`.
    pub fn sql_statement_at(&self, range: TextRange) -> Option<&SqlStatement> {
        let order = &self.data.sql_by_start;
        let sql = &self.data.sql;
        let at = order.partition_point(|&i| sql[i].range.start() < range.start());
        order[at..]
            .iter()
            .map(|&i| &sql[i])
            .take_while(|s| s.range.start() == range.start())
            .find(|s| s.range == range)
    }

    /// The names that hold input or credentials.
    pub fn taint(&self) -> &Taint {
        &self.data.taint
    }
}

#[cfg(test)]
impl SemanticModel {
    /// The label a jump to `name` (any case, with or without `$`) made from `unit` reaches.
    pub(crate) fn label_from(&self, unit: UnitId, name: &str) -> Option<&LabelRecord> {
        let target = self.data.unit_index.label(
            &self.data.units,
            unit.0,
            &normalize_name(name),
            Some(&self.data.visibility),
        )?;
        self.data.labels.iter().find(|l| l.unit.0 == target)
    }

    /// The unit a local call reaches, as the model resolves it.
    pub(crate) fn resolve_call(&self, call: &CallRecord) -> Option<UnitId> {
        self.data
            .unit_index
            .callee(
                &self.data.units,
                call.unit.0,
                &call.callee,
                Some(&self.data.visibility),
            )
            .map(UnitId)
    }

    /// The local calls whose target the script does not define, and the `Call`s that name a function or method.
    pub(crate) fn unresolved_calls(&self) -> impl Iterator<Item = &CallRecord> {
        self.data
            .calls
            .iter()
            .filter(|c| c.callee.script == L4gCallScript::Local && self.resolve_call(c).is_none())
    }
}
