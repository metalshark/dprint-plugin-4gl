use super::{ReferenceId, UnitId};
use crate::units::L4gDeclKind;
use biome_rowan::TextRange;

/// The index of a [`Binding`] in [`crate::SemanticModel::bindings`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BindingId(pub usize);

/// Where a binding can be seen from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BindingScope {
    /// Only the program unit that declares it (its parameters and its own lines, and those of its labels).
    Unit,
    /// A name declared in the main body. If a `Call` opens a new local class, a `Call`ed `Subprog` does not see it (no
    /// Sage page settles this here); resolution stays lenient and lets every unit see it, to avoid false
    /// positives, but the scope is recorded apart from `File` so a rule can tighten it.
    Script,
    /// A name declared in the body of a label outside every program unit: the label's own scope. A unit that jumps to the
    /// label does not see it.
    Label,
    /// The whole script: names declared with `Global`.
    File,
}

/// A name a script introduces: a variable, a parameter, a `For` column or a mask.
///
/// Labels and file aliases have their own records ([`crate::LabelRecord`], [`crate::Alias`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    pub id: BindingId,
    /// Upper case.
    pub name: String,
    pub kind: L4gDeclKind,
    pub unit: UnitId,
    pub scope: BindingScope,
    /// The range of the name where it is declared.
    pub range: TextRange,
    /// The declared type word, lower case.
    pub ty: Option<String>,
    /// The number of dimension groups of the declaration.
    pub dimensions: usize,
    /// For a parameter, the `Value`, `Const` or `Variable` line that gives its type and passing mode.
    pub argument_mode: Option<L4gDeclKind>,
    /// The references resolved in its own scope. A read in a label that shares the scope of the binding's program unit is
    /// kept with the label's component instead ([`crate::SemanticModel::shared_references_of`]);
    /// [`crate::SemanticModel::references_of`] lists both.
    pub references: Vec<ReferenceId>,
}
