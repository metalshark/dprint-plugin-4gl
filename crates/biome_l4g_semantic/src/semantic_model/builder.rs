use super::model::{AliasIndex, SemanticModelData, SharedReads};
use super::visibility::Visibility;
use super::{
    Alias, Binding, BindingId, BindingScope, CallRecord, LabelRecord, Reference, ReferenceId,
    SemanticModel, TableAccessRecord, TableSet, UnitId, UnitInfo,
};
use crate::assembly::{
    Assembly, SqlPieceKind, SqlSource, SqlStatement, VariableAssignment, continues, variable_of,
};
use crate::calls::UnitIndex;
use crate::events::{AliasKind, AssignTarget, ExecsqlEvent, SemanticEvent, extract_events};
use crate::known::is_known_global;
use crate::taint::Taint;
use crate::units::{L4gDeclKind, L4gUnit, L4gUnitKind, entry_units};
use biome_l4g_syntax::syntax_ext::L4gTableName;
use biome_l4g_syntax::{L4gRoot, is_builtin_function};
use biome_rowan::TextSize;
use rustc_hash::FxHashMap;
use std::ops::Range;

/// Builds the model of a script.
pub(crate) fn build(root: &L4gRoot) -> SemanticModel {
    let units = entry_units(root);
    let unit_index = UnitIndex::new(&units);
    let events = extract_events(&units);
    let mut unit_of_event = Vec::with_capacity(events.len());
    let mut event_ranges: Vec<Range<usize>> = vec![0..0; units.len()];
    let mut current = UnitId(0);
    for (position, event) in events.iter().enumerate() {
        match event {
            SemanticEvent::EnterUnit { index } => {
                current = UnitId(*index);
                event_ranges[*index].start = position;
            }
            SemanticEvent::ExitUnit { index } => event_ranges[*index].end = position + 1,
            _ => {}
        }
        unit_of_event.push(current);
    }

    let unit_info: Vec<UnitInfo> = event_ranges
        .into_iter()
        .map(|events| UnitInfo { events })
        .collect();

    // Bindings first: a label body may read a name the main body declares further down.
    let mut bindings: Vec<Binding> = Vec::new();
    let mut scopes = Scopes {
        unit: vec![FxHashMap::default(); units.len()],
        label: vec![FxHashMap::default(); units.len()],
        script: FxHashMap::default(),
        global: FxHashMap::default(),
        any_label: FxHashMap::default(),
        shared: FxHashMap::default(),
    };
    for (position, event) in events.iter().enumerate() {
        let SemanticEvent::Declaration(declared) = event else {
            continue;
        };
        let unit = unit_of_event[position];
        // A label inside a program unit shares that unit's scope.
        let owner = units[unit.0].parent.unwrap_or(unit.0);
        let is_program = units[owner].kind.is_program();
        // `Value`, `Const` and `Variable` lines of a program unit give a parameter its type and passing mode: they bind to
        // the parameter of the same name, they do not declare a second name.
        if is_program
            && matches!(
                declared.kind,
                L4gDeclKind::Value | L4gDeclKind::Const | L4gDeclKind::Variable
            )
            && let Some(&id) = scopes.unit[owner].get(&declared.name)
        {
            let binding = &mut bindings[id.0];
            if binding.kind == L4gDeclKind::Parameter && binding.argument_mode.is_none() {
                binding.argument_mode = Some(declared.kind);
                binding.ty.clone_from(&declared.ty);
                binding.dimensions = declared.dimensions;
                continue;
            }
        }
        let scope = if declared.kind == L4gDeclKind::Global {
            BindingScope::File
        } else if is_program {
            BindingScope::Unit
        } else if units[unit.0].kind == L4gUnitKind::Label {
            BindingScope::Label
        } else {
            BindingScope::Script
        };
        let map = match scope {
            BindingScope::Unit => &mut scopes.unit[owner],
            BindingScope::Label => &mut scopes.label[unit.0],
            BindingScope::Script => &mut scopes.script,
            BindingScope::File => &mut scopes.global,
        };
        // A second declaration of a name in one scope redeclares it: later reads resolve to the first, so a second
        // binding would be unreachable and read as unused.
        if map.contains_key(&declared.name) {
            continue;
        }
        let id = BindingId(bindings.len());
        map.insert(declared.name.clone(), id);
        if scope == BindingScope::Label {
            scopes.any_label.entry(declared.name.clone()).or_insert(id);
        }
        bindings.push(Binding {
            id,
            name: declared.name.clone(),
            kind: declared.kind,
            unit,
            scope,
            range: declared.range,
            ty: declared.ty.clone(),
            dimensions: declared.dimensions,
            argument_mode: None,
            references: Vec::new(),
        });
    }

    let visibility = Visibility::new(&units, &unit_index, &events, &unit_of_event);
    scopes.share(&units, &visibility);

    let mut references: Vec<Reference> = Vec::new();
    let mut shared_reads: SharedReads = FxHashMap::default();
    let mut aliases: Vec<Alias> = Vec::new();
    let mut table_accesses: Vec<TableAccessRecord> = Vec::new();
    let mut labels: Vec<LabelRecord> = Vec::new();
    let mut calls: Vec<CallRecord> = Vec::new();
    for (position, event) in events.iter().enumerate() {
        let unit = unit_of_event[position];
        match event {
            SemanticEvent::Reference(r) => {
                let resolution = scopes.resolve(&units, &visibility, unit.0, &r.name, r.scope_code);
                let binding = resolution.binding;
                // A built-in function (`left$(...)`) is not a variable, unless the script declares an array of that name.
                if binding.is_none()
                    && r.scope_code.is_none()
                    && !is_known_global(&r.name)
                    && is_builtin_function(&r.name)
                {
                    continue;
                }
                let id = ReferenceId(references.len());
                match resolution.shared {
                    // A use in every program unit of the component that declares the name: recorded once for the
                    // component, see `SemanticModel::references_of`.
                    Some(component) => {
                        let group = shared_reads
                            .entry(r.name.clone())
                            .or_default()
                            .entry(component)
                            .or_default();
                        group.references.push(id);
                        group.reads |= r.access.reads();
                    }
                    None => {
                        if let Some(binding) = binding {
                            bindings[binding.0].references.push(id);
                        }
                    }
                }
                if let Some(script) = resolution.script {
                    bindings[script.0].references.push(id);
                }
                references.push(Reference {
                    id,
                    name: r.name.clone(),
                    range: r.range,
                    access: r.access,
                    context: r.context,
                    unit,
                    scope_code: r.scope_code,
                    binding,
                    known_global: binding.is_none() && is_known_global(&r.name),
                });
            }
            SemanticEvent::AliasDeclaration(a) => aliases.push(Alias {
                name: a.alias.clone(),
                kind: a.kind,
                range: a.range,
                unit,
                table: a.table.clone(),
                linked: a.linked.clone(),
                resolved: None,
            }),
            SemanticEvent::TableAccess(t) => table_accesses.push(TableAccessRecord {
                alias: t.alias.as_ref().map(|a| a.to_ascii_uppercase()),
                table: None,
                verb: t.verb.clone(),
                access: t.access,
                range: t.range,
                unit,
            }),
            SemanticEvent::Label { name, range } => labels.push(LabelRecord {
                name: name.clone(),
                range: *range,
                unit,
                parent: units[unit.0].parent.map(UnitId),
            }),
            SemanticEvent::Call(c) => calls.push(CallRecord {
                callee: c.callee.clone(),
                names: c.names.clone(),
                unit,
            }),
            _ => {}
        }
    }

    let alias_index = AliasIndex::new(&units, &aliases, &visibility);
    resolve_aliases(
        &units,
        &visibility,
        &alias_index,
        &mut aliases,
        &mut table_accesses,
    );

    let taint = Taint::propagate(&units, &events);

    let assignments = Assignments::new(&units, &events, &unit_of_event);
    let mut sql: Vec<SqlStatement> = Vec::new();
    for (position, event) in events.iter().enumerate() {
        let SemanticEvent::Execsql(execsql) = event else {
            continue;
        };
        let unit = unit_of_event[position].0;
        sql.push(sql_statement(
            execsql,
            &assignments,
            &units,
            units[unit].owner(unit),
            &taint,
        ));
    }
    let mut sql_by_start: Vec<usize> = (0..sql.len()).collect();
    sql_by_start.sort_by_key(|&i| sql[i].range.start());

    SemanticModel::from_data(SemanticModelData {
        root: root.clone(),
        units,
        #[cfg(test)]
        unit_index,
        unit_info,
        events,
        bindings,
        references,
        shared_reads,
        aliases,
        alias_index,
        table_accesses,
        labels,
        calls,
        visibility,
        sql,
        sql_by_start,
        sql_code: Default::default(),
        taint,
    })
}

/// Fills [`Alias::resolved`] and [`TableAccessRecord::table`]: each declaration and each access finds the declaration it
/// sees (see [`AliasIndex::find`]). A `Link` combines the tables of the aliases it names as they stand where it is written.
fn resolve_aliases(
    units: &[L4gUnit],
    visibility: &Visibility,
    index: &AliasIndex,
    aliases: &mut [Alias],
    table_accesses: &mut [TableAccessRecord],
) {
    for position in 0..aliases.len() {
        let alias = &aliases[position];
        let resolved = match alias.kind {
            AliasKind::File => match &alias.table {
                Some(L4gTableName::Named(table)) => Some(TableSet {
                    tables: vec![table.clone()],
                    dynamic: false,
                }),
                _ => None,
            },
            AliasKind::Link => {
                let mut tables: Vec<String> = Vec::new();
                for linked in &alias.linked {
                    if let Some(found) = index.find(
                        aliases,
                        units,
                        visibility,
                        alias.unit.0,
                        alias.range.start(),
                        linked,
                    ) && found != position
                        && let Some(set) = &aliases[found].resolved
                    {
                        for table in &set.tables {
                            if !tables.contains(table) {
                                tables.push(table.clone());
                            }
                        }
                    }
                }
                (!tables.is_empty()).then_some(TableSet {
                    tables,
                    dynamic: false,
                })
            }
            AliasKind::Result => None,
        };
        aliases[position].resolved = resolved;
    }
    for record in table_accesses {
        record.table = record.alias.as_deref().and_then(|name| {
            let found = index.find(
                aliases,
                units,
                visibility,
                record.unit.0,
                record.range.start(),
                name,
            )?;
            aliases[found].resolved.clone()
        });
    }
}

type Scope = FxHashMap<String, BindingId>;

/// The name tables of a script by scope class, and the lookup over them.
struct Scopes {
    /// Per owning program unit: parameters and the lines of the unit and of the labels inside it.
    unit: Vec<Scope>,
    /// Per label outside every program unit: its own declarations.
    label: Vec<Scope>,
    /// The main body.
    script: Scope,
    /// `Global` lines.
    global: Scope,
    /// The first label-owned binding of each name, for a label that reads a name another label declares.
    any_label: Scope,
    /// Per name, per component (see [`Visibility`]), the first binding of the name in a program unit of the component.
    shared: FxHashMap<String, FxHashMap<usize, BindingId>>,
}

/// What a reference resolves to.
struct Resolution {
    binding: Option<BindingId>,
    /// The component whose program units the reference is a use in, for a name read in a label that shares their scope.
    shared: Option<usize>,
    /// The main body's binding of the name, which a reference in a shared label is a use of too.
    script: Option<BindingId>,
}

impl Scopes {
    /// Fills [`Self::shared`] once the bindings and the components are known.
    fn share(&mut self, units: &[L4gUnit], visibility: &Visibility) {
        for (index, unit) in units.iter().enumerate() {
            if !unit.kind.is_program() {
                continue;
            }
            let component = visibility.component(index);
            for (name, id) in &self.unit[index] {
                self.shared
                    .entry(name.clone())
                    .or_default()
                    .entry(component)
                    .or_insert(*id);
            }
        }
    }

    /// Resolves `name` read in unit `unit`, with the scope code written on it if any.
    ///
    /// `[S]`, `[G]` and `[F]` name system variables, table metadata and fields: they never bind. `[V]` binds to a
    /// `Global`. `[L]` binds to locals (never a `Global`). A name with no code tries, in order: the unit's own program
    /// unit; the label's own lines; the program units whose scope the label shares (a label runs in each caller's scope,
    /// so the reference is a use in every one that declares the name, and in the main body's name too); the main body;
    /// the globals; and last any other label's lines, for a label that a jump from another label reaches. A `Local` in a
    /// different label never takes a name from the program unit that declares it as a parameter.
    fn resolve(
        &self,
        units: &[L4gUnit],
        visibility: &Visibility,
        unit: usize,
        name: &str,
        code: Option<char>,
    ) -> Resolution {
        let one = |binding: Option<&BindingId>| Resolution {
            binding: binding.copied(),
            shared: None,
            script: None,
        };
        match code {
            Some('S' | 'G' | 'F') => return one(None),
            Some('V') => return one(self.global.get(name)),
            _ => {}
        }
        let owner = units[unit].owner(unit);
        if let Some(own) = self.unit[owner]
            .get(name)
            .or_else(|| self.label[unit].get(name))
        {
            return one(Some(own));
        }
        if let Some(component) = visibility.shared(units, unit)
            && let Some(first) = self.shared.get(name).and_then(|s| s.get(&component))
        {
            return Resolution {
                binding: Some(*first),
                shared: Some(component),
                script: self.script.get(name).copied(),
            };
        }
        let found = self
            .script
            .get(name)
            .or_else(|| {
                if code == Some('L') {
                    None
                } else {
                    self.global.get(name)
                }
            })
            .or_else(|| self.any_label.get(name));
        one(found)
    }
}

/// The assignments to plain variables, by name, each with the program unit that owns it, in source order per owner.
struct Assignments<'a> {
    by_name: FxHashMap<&'a str, Vec<OwnedAssignment>>,
}

struct OwnedAssignment {
    owner: usize,
    start: TextSize,
    /// `true` for an `=` to the whole variable whose value does not start with the variable itself: the value is set
    /// afresh. `X += ...`, `X = X + ...` and `X(I) = ...` add to it.
    fresh: bool,
    /// The index in the owner's list of the last assignment at or before this one that sets the value afresh, or of the
    /// owner's first assignment when none does.
    chain_start: usize,
    assignment: VariableAssignment,
}

impl<'a> Assignments<'a> {
    fn new(units: &[L4gUnit], events: &'a [SemanticEvent], unit_of_event: &[UnitId]) -> Self {
        let mut by_name: FxHashMap<&str, Vec<OwnedAssignment>> = FxHashMap::default();
        for (position, event) in events.iter().enumerate() {
            if let SemanticEvent::Assignment(a) = event
                && let AssignTarget::Variable(name) = &a.target
            {
                let unit = unit_of_event[position].0;
                by_name.entry(name).or_default().push(OwnedAssignment {
                    owner: units[unit].owner(unit),
                    start: a.range.start(),
                    fresh: !a.appends && !a.element && !continues(&a.value, name),
                    chain_start: 0,
                    assignment: VariableAssignment {
                        value: a.value.clone(),
                        appends: a.appends,
                    },
                });
            }
        }
        for list in by_name.values_mut() {
            list.sort_by_key(|a| (a.owner, a.start));
            let mut chain_start = 0;
            for index in 0..list.len() {
                if list[index].fresh || index == 0 || list[index - 1].owner != list[index].owner {
                    chain_start = index;
                }
                list[index].chain_start = chain_start;
            }
        }
        Self { by_name }
    }

    /// The assignments to `name` that build the value a statement at `offset` in `owner` reads: those of the same owner
    /// written before it, from the last one that sets the value afresh.
    fn before(&self, name: &str, owner: usize, offset: TextSize) -> &[OwnedAssignment] {
        let Some(list) = self.by_name.get(name) else {
            return &[];
        };
        let end = list.partition_point(|a| (a.owner, a.start) < (owner, offset));
        match end.checked_sub(1).map(|last| &list[last]) {
            Some(last) if last.owner == owner => &list[last.chain_start..end],
            _ => &[],
        }
    }
}

/// The SQL of one statement in `owner`. The text of a variable comes from its assignments (see [`Assignments::before`]);
/// in a label outside every program unit, which runs in the main body's scope, the main body's assignments written
/// before the statement start the text when the label does not set it afresh.
fn sql_statement(
    execsql: &ExecsqlEvent,
    assignments: &Assignments,
    units: &[L4gUnit],
    owner: usize,
    taint: &Taint,
) -> SqlStatement {
    let mut assembly = Assembly::default();
    let mut variable = None;
    let mut source = SqlSource::Expression;
    if let Some(expression) = &execsql.sql {
        if let Some(name) = variable_of(expression) {
            let offset = execsql.range.start();
            let own = assignments.before(&name, owner, offset);
            let inherited = if units[owner].kind == L4gUnitKind::Label
                && own.first().is_none_or(|a| !a.fresh)
            {
                assignments.before(&name, 0, offset)
            } else {
                &[]
            };
            assembly.push_assignments(&name, inherited.iter().chain(own).map(|a| &a.assignment));
            variable = Some(name);
            source = SqlSource::Variable;
        } else {
            assembly.push_expression(expression, None);
        }
    }
    let (text, mut pieces, tokens, facts) = assembly.finish(execsql.from.as_deref());
    let mut marked = false;
    for piece in &mut pieces {
        if let SqlPieceKind::Placeholder { names } = &piece.kind {
            piece.marked = names.iter().any(|n| taint.is_marked_text(n));
            marked |= piece.marked;
        }
    }
    SqlStatement {
        range: execsql.range,
        kind: execsql.kind,
        source,
        variable,
        from: execsql.from.clone(),
        text,
        pieces,
        tokens,
        facts,
        marked,
    }
}
