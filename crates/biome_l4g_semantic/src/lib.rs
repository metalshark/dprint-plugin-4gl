//! The semantic model of Sage X3 4GL (L4G) scripts.
//!
//! [`semantic_model`] splits a script into entry units ([`L4gUnit`]: the main body, each label block and each program
//! unit), extracts [`events`], and builds a [`SemanticModel`] with:
//!
//! - bindings and references per unit, with unresolved references kept apart;
//! - the tables behind file aliases and the statements that read and write them;
//! - labels and calls, and the labels that share the scope of the program units jumping to them;
//! - the SQL each `Execsql` and `For ... Sql` runs, assembled from literal and variable pieces ([`assembly`]) and tokenized ([`sql`]);
//! - the names that hold input or credentials ([`taint`]).
//!
//! The SQL tokeniser is not a SQL parser. It tracks parenthesis depth, keeps strings and comments apart from words,
//! and reads the tables a statement names; a rule that needs more must say so.

#![deny(clippy::use_self)]

pub mod assembly;
mod calls;
pub mod events;
pub mod known;
mod semantic_model;
pub mod sql;
pub mod taint;
mod units;

pub use calls::{L4gCallScript, L4gCallee, L4gCalleeKind};
pub use semantic_model::{
    Alias, Binding, BindingId, BindingScope, CallRecord, LabelRecord, Reference, ReferenceId,
    SemanticModel, TableAccessRecord, TableSet, UnitId,
};
pub use units::{L4gDeclKind, L4gDeclaredName, L4gUnit, L4gUnitKind};

use biome_l4g_syntax::L4gRoot;

/// Builds the semantic model of a script.
pub fn semantic_model(root: &L4gRoot) -> SemanticModel {
    semantic_model::build(root)
}

#[cfg(test)]
mod tests;
