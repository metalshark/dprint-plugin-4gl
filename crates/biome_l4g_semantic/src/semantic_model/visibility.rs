use super::UnitId;
use crate::calls::{L4gCallScript, UnitIndex};
use crate::events::SemanticEvent;
use crate::units::{L4gUnit, L4gUnitKind};
use rustc_hash::FxHashMap;

/// Which labels outside every program unit share the scope of which program units.
///
/// A label runs in the scope of the program units that jump to it (`Gosub`, `Goto`, `Onerrgo`, `Onintgo`, through
/// other labels too): the names such a unit declares are visible in the label body. A `Call` opens a new scope instead.
///
/// Every local jump that is not made from the main body joins the program unit (or top-level label) it is made from and
/// the one it reaches into one component. A top-level label then sees the names of every program unit of its
/// component. That is coarser than following each path (when two units jump to one label, every label either reaches
/// sees the names of both), and it keeps the cost linear: each unit belongs to one component, so the names, the reads
/// and the aliases of a component are stored once.
///
/// The main body and a top-level label that no program unit reaches run in the scope of whoever enters the script: a
/// supervisor or another script (`Gosub LABEL From SCRIPT`) that has its own locals. See [`Visibility::in_caller_scope`].
#[derive(Debug)]
pub(crate) struct Visibility {
    /// The component of each unit; a label inside a program unit is in the unit's component.
    component: Vec<usize>,
    /// `true` for a component that holds a program unit.
    has_program: Vec<bool>,
    /// `true` for a unit that a program unit reaches through local jumps, followed in their direction.
    reached: Vec<bool>,
    /// The first label inside a program unit of each component, by component and name.
    labels: FxHashMap<(usize, String), usize>,
}

impl Visibility {
    /// Two passes: a handler label outside a program unit, reached by `Onerrgo`, may jump back into a label of that unit,
    /// so the second pass resolves jumps with the components the first pass found.
    pub(crate) fn new(
        units: &[L4gUnit],
        unit_index: &UnitIndex,
        events: &[SemanticEvent],
        unit_of_event: &[UnitId],
    ) -> Self {
        let first = Self::link(units, unit_index, events, unit_of_event, None);
        Self::link(units, unit_index, events, unit_of_event, Some(&first))
    }

    fn link(
        units: &[L4gUnit],
        unit_index: &UnitIndex,
        events: &[SemanticEvent],
        unit_of_event: &[UnitId],
        context: Option<&Self>,
    ) -> Self {
        let mut sets = DisjointSets::new(units.len());
        let mut jumps: Vec<Vec<usize>> = vec![Vec::new(); units.len()];
        for (position, event) in events.iter().enumerate() {
            let SemanticEvent::Call(call) = event else {
                continue;
            };
            let caller = unit_of_event[position].0;
            if !call.callee.kind.is_jump()
                || call.callee.script != L4gCallScript::Local
                || units[caller].kind == L4gUnitKind::Main
            {
                continue;
            }
            if let Some(target) = unit_index.label(units, caller, &call.callee.name, context) {
                let (from, to) = (units[caller].owner(caller), units[target].owner(target));
                sets.union(from, to);
                jumps[from].push(to);
            }
        }
        // Walk the jumps forward from every program unit.
        let mut reached: Vec<bool> = units.iter().map(|unit| unit.kind.is_program()).collect();
        let mut pending: Vec<usize> = (0..units.len()).filter(|&index| reached[index]).collect();
        while let Some(from) = pending.pop() {
            for &to in &jumps[from] {
                if !reached[to] {
                    reached[to] = true;
                    pending.push(to);
                }
            }
        }
        let has_program = sets.has_program(units);
        let component: Vec<usize> = (0..units.len())
            .map(|index| sets.find(units[index].owner(index)))
            .collect();
        let mut labels = FxHashMap::default();
        for (index, unit) in units.iter().enumerate() {
            if unit.kind == L4gUnitKind::Label
                && unit.parent.is_some()
                && let Some(name) = &unit.name
            {
                labels
                    .entry((component[index], name.clone()))
                    .or_insert(index);
            }
        }
        Self {
            component,
            has_program,
            reached,
            labels,
        }
    }

    /// The component whose program units' names a unit sees: `Some` for a label outside every program unit whose
    /// component holds a program unit.
    pub(crate) fn shared(&self, units: &[L4gUnit], unit: usize) -> Option<usize> {
        let component = self.component[unit];
        (is_top_level_label(&units[unit]) && self.has_program[component]).then_some(component)
    }

    /// `true` for code that runs in the scope of whoever enters the script: the main body, and a label outside every
    /// program unit that no program unit reaches. Such code sees names this script does not declare, and a `Local` it
    /// declares lives on in that scope for the next label entered.
    pub(crate) fn in_caller_scope(&self, units: &[L4gUnit], unit: usize) -> bool {
        units[unit].kind == L4gUnitKind::Main
            || (is_top_level_label(&units[unit]) && !self.reached[unit])
    }

    /// The component of a unit.
    pub(crate) fn component(&self, unit: usize) -> usize {
        self.component[unit]
    }

    /// The label `name` (upper case) inside a program unit of the component a top-level label `caller` shares.
    pub(crate) fn label(&self, units: &[L4gUnit], caller: usize, name: &str) -> Option<usize> {
        let component = self.shared(units, caller)?;
        self.labels.get(&(component, name.to_string())).copied()
    }
}

fn is_top_level_label(unit: &L4gUnit) -> bool {
    unit.kind == L4gUnitKind::Label && unit.parent.is_none()
}

/// Union-find with path halving.
struct DisjointSets {
    parent: Vec<usize>,
}

impl DisjointSets {
    fn new(len: usize) -> Self {
        Self {
            parent: (0..len).collect(),
        }
    }

    fn find(&mut self, mut index: usize) -> usize {
        while self.parent[index] != index {
            self.parent[index] = self.parent[self.parent[index]];
            index = self.parent[index];
        }
        index
    }

    fn union(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        if a != b {
            self.parent[a.max(b)] = a.min(b);
        }
    }

    /// For each root, `true` when its set holds a program unit.
    fn has_program(&mut self, units: &[L4gUnit]) -> Vec<bool> {
        let mut has = vec![false; units.len()];
        for (index, unit) in units.iter().enumerate() {
            if unit.kind.is_program() {
                let root = self.find(index);
                has[root] = true;
            }
        }
        has
    }
}
