use super::{BindingId, UnitId};
use crate::events::{Access, RefContext};
use biome_rowan::TextRange;

/// The index of a [`Reference`] in [`crate::SemanticModel::references`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReferenceId(pub usize);

/// A use of a name as a variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    pub id: ReferenceId,
    /// Upper case.
    pub name: String,
    pub range: TextRange,
    pub access: Access,
    pub context: RefContext,
    pub unit: UnitId,
    /// The scope code of `[L]NAME`.
    pub scope_code: Option<char>,
    /// The binding the name resolves to, looked up in order in its program unit, the label's own lines, the program units
    /// that jump to the label, the main body, the globals (not for `[L]`) and the other labels. `[V]` looks only at the
    /// globals; `[S]`, `[G]` and `[F]` never bind.
    pub binding: Option<BindingId>,
    /// `true` when the name is a platform-defined global (`fstat`).
    pub known_global: bool,
}

impl Reference {
    /// `true` when the name resolves to nothing: no binding and no known global. A name with the scope code `[S]`, `[G]`
    /// or `[F]` (system variable, table metadata, field) lives outside the script's declarations and is never unresolved.
    pub fn is_unresolved(&self) -> bool {
        self.binding.is_none()
            && !self.known_global
            && !matches!(self.scope_code, Some('S' | 'G' | 'F'))
    }
}
