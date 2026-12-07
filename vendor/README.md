# Vendored crates

Two crates of the Biome fork that loads this plugin as a language plugin, copied unmodified:

| Folder | Crate | What the plugin uses it for |
|---|---|---|
| `biome_plugin_sdk` | `biome_plugin_sdk` | `generate_plugin_code!`, which writes dprint's schema 4 exports and the exports of the Biome lint extension, and the `LintHandler` trait |
| `biome_plugin_types` | `biome_plugin_types` | the JSON types of the lint extension (`LintInfo`, `LintRequest`, `Analysis`, `ConfigIssue`) |

- Source: <https://github.com/metalshark/biome>, commit `f63ab1a7e829b408f12debc68036ce215e925447`, folders `crates/biome_plugin_sdk` and `crates/biome_plugin_types`. Neither crate is on crates.io.
- Licence: MIT OR Apache-2.0, as Biome (`LICENSE-MIT` and `LICENSE-APACHE` in each folder). `biome_plugin_sdk/src/state.rs` adapts dprint-core's Wasm plugin state (MIT, `biome_plugin_sdk/LICENSE-dprint-core`). See `THIRD_PARTY_NOTICES.md`.

Every file under the two folders is the upstream file, byte for byte, including the SDK's example guest (`biome_plugin_sdk/tests/guest`) and the types' JSON schemas. The one file here that is not upstream's is `Cargo.toml` beside this README: `biome_plugin_types` inherits its package fields, its dependencies and its lints from Biome's workspace, so that file is a workspace that gives them the values of Biome's root `Cargo.toml` at the same commit. `biome_plugin_sdk` has its own `[workspace]` upstream, and keeps it.

## How they are built

`crates/dprint-plugin-4gl` depends on both by path (the `biome_plugin_*` lines of the root `Cargo.toml`); the SDK only with the plugin's `wasm` feature. The repository workspace excludes `vendor`, so its clippy, tests and docs do not run on these crates; they build with the repository's toolchain, profiles and `Cargo.lock`. The SDK's `formatting` feature must equal the `formatting` feature of the plugin's own `dprint-core`, which this repository keeps off (`default-features = false`), so the SDK is used without it.

## Refreshing

1. In a clone of the fork, at the new commit `<sha>`, from this repository's root:

   ```shell
   rm -rf vendor/biome_plugin_sdk vendor/biome_plugin_types
   git -C <fork> archive <sha> crates/biome_plugin_sdk crates/biome_plugin_types | tar -x -C vendor --strip-components=1
   ```

2. Compare the fork's root `Cargo.toml` with `vendor/Cargo.toml`: the `[workspace.package]` values, the `schemars`, `serde` and `serde_json` lines and the lint table.
3. Write the new commit in this README and in `THIRD_PARTY_NOTICES.md`.
4. Run the [Checks](../CONTRIBUTING.md#checks); `scripts/check-wasm-guest.sh` lists the exports the plugin must have, so a change in the SDK's exports shows there.
