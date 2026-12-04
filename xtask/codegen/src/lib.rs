//! Grammar code generator: turns `l4g.ungram` and `l4g_kinds_src.rs` into the generated files of
//! `biome_l4g_syntax` and `biome_l4g_factory`.
//!
//! Vendored from Biome (`xtask/codegen`), cut to the grammar generator and one language. The Biome
//! release commit it is copied from is recorded in `THIRD_PARTY_NOTICES.md`; it is the commit the
//! published 0.7.3 crates were built from, so the generated code matches their API.

mod ast;
mod ast_src;
mod formatter;
mod generate_macros;
mod generate_node_factory;
mod generate_nodes;
mod generate_nodes_mut;
mod generate_syntax_factory;
mod generate_syntax_kinds;
mod glue;
mod kind_src;
mod l4g_kinds_src;
mod language_kind;

use bpaf::Bpaf;
use glue::fs2;
use std::path::Path;

pub use self::ast::generate_ast;
pub use self::formatter::generate_formatters;
pub use self::glue::{Result, project_root, pushd};

/// Writes `contents` to `path` when it differs from what is there.
pub fn update(path: &Path, contents: &str) -> Result<()> {
    if fs2::read_to_string(path).is_ok_and(|old_contents| old_contents == contents) {
        return Ok(());
    }

    eprintln!("updating {}", path.display());
    if let Some(parent) = path.parent()
        && !parent.exists()
    {
        fs2::create_dir_all(parent)?;
    }
    fs2::write(path, contents)
}

#[derive(Debug, Clone, Bpaf)]
#[bpaf(options)]
pub enum TaskCommand {
    /// Transforms the ungram file into AST
    #[bpaf(command)]
    Grammar,
    /// Writes the missing formatter stubs, the `mod.rs` files and `generated.rs` of the formatter crate
    #[bpaf(command)]
    Formatter,
}
