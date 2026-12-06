//! The semantic model of a script: units, bindings, references, aliases, labels, calls, SQL and taint.

mod binding;
mod builder;
mod model;
mod reference;
mod visibility;

pub use binding::{Binding, BindingId, BindingScope};
pub use model::{
    Alias, CallRecord, LabelRecord, SemanticModel, TableAccessRecord, TableSet, UnitId,
};
pub use reference::{Reference, ReferenceId};

pub(crate) use builder::build;
pub(crate) use model::UnitInfo;
pub(crate) use visibility::Visibility;
