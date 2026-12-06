//! The Sage X3 4GL formatter as a dprint plugin (plugin schema 4), built on `biome_l4g_formatter`.
//!
//! The crate is a library for the tests, and a `cdylib` that becomes `plugin.wasm` when built with the `wasm`
//! feature for `wasm32-unknown-unknown`.
//!
//! * [`configuration`] turns dprint's configuration into the formatter's options.
//! * [`format_text()`] decodes, parses and formats one file, and reports parse errors as an error value.
//! * [`linter`] lists the lint rules of `biome_l4g_analyze` and reads the `linter` key that selects them.
//! * [`lint`] lints and fixes one file for the Biome lint extension.

pub mod configuration;
pub mod format_text;
pub mod lint;
pub mod linter;
/// The wasm module's entry point; it is built for `wasm32-unknown-unknown`, and its tests run natively with the
/// `wasm` feature (the handler trait comes with that feature).
#[cfg(all(feature = "wasm", any(test, all(target_arch = "wasm32", target_os = "unknown"))))]
mod wasm_plugin;
// A native build with the `wasm` feature (`--all-features`) leaves the handler out, and with it the SDK's one use,
// which cargo would report as an unused dependency.
#[cfg(feature = "wasm")]
use biome_plugin_sdk as _;

pub use configuration::{Configuration, resolve_config};
pub use format_text::{FormatFailure, MAX_FILE_BYTES, decode, format_text};
