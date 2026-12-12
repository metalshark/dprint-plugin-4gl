//! Taint: which names hold input and which hold credentials.
//!
//! A parameter of a program unit is input: its caller is another script or a web service. The credential names are
//! data in [`crate::known`]. An assignment taints its target when its value reads a marked identifier, until nothing
//! changes. Names are compared file-wide, so two units that use one name share its taint. Where marked data must not
//! arrive is for the rules to say.

use crate::events::{AssignTarget, SemanticEvent};
use crate::known::{is_non_text_type, is_secret_name};
use crate::units::{L4gDeclKind, L4gUnit};
use rustc_hash::{FxHashMap, FxHashSet};

/// The taint of one script.
#[derive(Debug, Clone, Default)]
pub struct Taint {
    /// Names that hold input of any type.
    marked: FxHashSet<String>,
    /// Names that hold input that can carry a quote or an operator: the input names minus the numeric and date ones.
    marked_text: FxHashSet<String>,
    secrets: FxHashSet<String>,
}

impl Taint {
    /// `true` when `name` holds input.
    pub fn is_marked(&self, name: &str) -> bool {
        contains_name(&self.marked, name)
    }

    /// `true` when `name` holds input that can carry text.
    pub fn is_marked_text(&self, name: &str) -> bool {
        contains_name(&self.marked_text, name)
    }

    /// `true` when `name` holds a credential.
    pub fn is_secret(&self, name: &str) -> bool {
        contains_name(&self.secrets, name)
    }

    /// Computes the names that hold input or credentials.
    pub(crate) fn propagate(units: &[L4gUnit], events: &[SemanticEvent]) -> Self {
        let mut taint = Self::default();
        for unit in units.iter().filter(|u| u.kind.is_program()) {
            for (name, _) in unit.parameter_names() {
                taint.marked.insert(name);
            }
        }
        let mut non_text: FxHashSet<String> = FxHashSet::default();
        for event in events {
            match event {
                SemanticEvent::Declaration(d) => {
                    // A `For` column is a loop variable of its own: its type does not change a same-named parameter.
                    if d.ty.as_deref().is_some_and(is_non_text_type)
                        && !matches!(d.kind, L4gDeclKind::Parameter | L4gDeclKind::ForColumn)
                    {
                        non_text.insert(d.name.clone());
                    }
                    if is_secret_name(&d.name) {
                        taint.secrets.insert(d.name.clone());
                    }
                }
                SemanticEvent::Reference(r) if is_secret_name(&r.name) => {
                    taint.secrets.insert(r.name.clone());
                }
                SemanticEvent::FieldUse(f) if is_secret_name(&f.field) => {
                    taint.secrets.insert(f.field.clone());
                }
                SemanticEvent::Assignment(a) => {
                    for name in &a.names {
                        if is_secret_name(name) {
                            taint.secrets.insert(name.clone());
                        }
                    }
                }
                _ => {}
            }
        }
        taint.marked_text = taint
            .marked
            .iter()
            .filter(|n| !non_text.contains(*n))
            .cloned()
            .collect();
        // For each name, the variables that an assignment reading it writes.
        let mut writes_from: FxHashMap<&str, Vec<&str>> = FxHashMap::default();
        for event in events {
            if let SemanticEvent::Assignment(a) = event
                && let AssignTarget::Variable(target) = &a.target
            {
                for name in &a.names {
                    writes_from.entry(name).or_default().push(target);
                }
            }
        }
        spread(&mut taint.marked, &writes_from);
        spread(&mut taint.marked_text, &writes_from);
        spread(&mut taint.secrets, &writes_from);
        taint
    }
}

/// The semantic model already normalizes names. Only source spellings with
/// lowercase ASCII need a temporary string for the lookup.
fn contains_name(set: &FxHashSet<String>, name: &str) -> bool {
    if set.is_empty() {
        return false;
    }
    if name.bytes().any(|byte| byte.is_ascii_lowercase()) {
        set.contains(&name.to_ascii_uppercase())
    } else {
        set.contains(name)
    }
}

/// Adds to `set` every variable an assignment writes from a name already in it, through any number of assignments. Each
/// name enters the work list once, so the cost is linear in the size of `writes_from`.
fn spread(set: &mut FxHashSet<String>, writes_from: &FxHashMap<&str, Vec<&str>>) {
    // Queue borrowed adjacency lists. The graph owns these independently of
    // the growing set, and leaves never need a work-list entry.
    let mut work: Vec<_> = set
        .iter()
        .filter_map(|name| writes_from.get(name.as_str()))
        .collect();
    while let Some(targets) = work.pop() {
        for &target in targets {
            if !set.contains(target) {
                set.insert(target.to_owned());
                if let Some(next) = writes_from.get(target) {
                    work.push(next);
                }
            }
        }
    }
}
