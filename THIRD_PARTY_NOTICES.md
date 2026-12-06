# Third-party notices

This file lists third-party material that the Sage X3 4GL (`l4g`) crates in this repository include or adapt. This repository is licensed MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).

## Sage X3 4GL public documentation (word lists)

- Sources (public Sage developer documentation):
  - Keywords glossary: <https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/x3script-keywords-glossary.md>
  - Instructions: <https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/instructions/>
- Used in: `crates/biome_l4g_syntax/src/words.rs` (statement verbs not typed by the grammar, and built-in function names). The lists are maintained against those pages; they are not a copy of any third-party TextMate or editor project.
- Licence: Sage's site terms apply to their documentation. The tables in this repository are factual word lists used for parsing, not a reproduction of Sage's prose.

## Biome

- Source: <https://github.com/biomejs/biome>, at commit `476c04576d67594794ca8bd3e2c098bc607c4dd8`, the commit the 0.7.3 crates on crates.io were built from. The 0.7.x patch releases do not mix: every sibling requires `^0.7.3`, so the `biome_*` dependencies move together. The commit is the `sha1` in the `.cargo_vcs_info.json` of the published crates, and generated code is emitted for the API of that commit.
- Used in:
  - `xtask/codegen` (the grammar generator: `ast.rs`, `generate_nodes.rs`, `generate_nodes_mut.rs`, `generate_syntax_kinds.rs`, `generate_node_factory.rs`, `generate_syntax_factory.rs`, `generate_macros.rs`, `kind_src.rs`, `language_kind.rs`, the formatter stub generator `formatter.rs`, `glue.rs`, which is Biome's `xtask/glue` crate folded in, and `ast_src.rs`, which is the type half of Biome's `js_kinds_src.rs`), cut to one language;
  - `xtask/ungrammar` (`biome_ungrammar`, Biome's fork of rust-analyzer's Ungrammar, whose `LICENSE` and `LICENSE-APACHE` files are kept beside it);
  - `crates/tests_macros`;
  - `patches/biome_diagnostics_categories` (the published 0.7.3 package, used through `[patch.crates-io]`);
  - the repository configuration files `rustfmt.toml`, `clippy.toml` and the workspace lint table in `Cargo.toml`.

  Each folder is a copy that a refresh replaces whole. The deviations from upstream are:

  - `xtask/codegen`: cut to one language (`l4g.ungram`, `l4g_kinds_src` and the L4g arm of `to_string`); the Biome-wide commands and the grit, css and js code are removed. `formatter.rs` drops the git status check and staging (`git2`), because it only creates missing stubs and rewrites the generated files, so a dirty tree is harmless; in place of that check it refuses to delete a file in the formatter's language folder that no node of the grammar names and that does not carry the generator's header, and stops before it writes anything; its generated-file header names this repository's command; the other languages and the CSS property special case are removed.
  - `glue.rs` (from `xtask/glue`): cut to what the grammar and formatter generators use; `run_rustfmt` and the `RUSTUP_TOOLCHAIN=stable` override in `ensure_rustfmt` are removed, so rustfmt runs from the repository toolchain and generated files do not depend on the user's stable rustfmt.
  - `xtask/ungrammar`: byte-identical to `crates/biome_ungrammar` at the release commit apart from the manifest. It is not on crates.io, and the published `ungrammar` crate lacks `||` and `&&` (see its README).
  - `patches/biome_diagnostics_categories`: the 53 `lint/...` categories of `biome_l4g_analyze` are added to `src/categories.rs`; the files cargo adds to a package are left out (see `patches/README.md`).
  - `crates/tests_macros`: paths embedded in generated tests are relative to `CARGO_MANIFEST_DIR`; `biome_string_case` replaces the `case` crate; and one `map_or_default` replaces `map(..).unwrap_or_default()`, which fails `clippy::map_unwrap_or` under `-D warnings` on the repository toolchain.

  The history of these folders is in git: `git log -- <folder>`, and `git diff --stat` against the release commit for the size of each deviation.
- Depended on from crates.io, not copied: the other `biome_*` crates at `=0.7.3`.
- Licence: MIT OR Apache-2.0 (full texts in `LICENSE-MIT` and `LICENSE-APACHE`)

```text
Copyright (c) 2023-present Biome Developers and Contributors.
Copyright (c) 2020-2023 Rome Tools is Rome Tools, Inc. and its affiliates.
```

## Biome plugin SDK (the Biome fork)

- Source: <https://github.com/metalshark/biome>, the fork of Biome that loads WebAssembly language plugins, at commit `c537ad09e8346f907a5a5f21f5ee28e046a5698c`: the folders `crates/biome_plugin_sdk` and `crates/biome_plugin_types`.
- Used in: `vendor/biome_plugin_sdk` and `vendor/biome_plugin_types`, copies that a refresh replaces whole, with no deviation from upstream; `vendor/Cargo.toml` gives `biome_plugin_types` the workspace values of the fork's root `Cargo.toml` (see `vendor/README.md`). `crates/dprint-plugin-4gl` links both into `plugin.wasm`: the SDK writes the module's exports, dprint's schema 4 and the Biome lint extension.
- `biome_plugin_sdk/src/state.rs` follows `dprint_core::plugins::wasm::WasmPluginState` of dprint-core 0.80.0 (MIT, Copyright (c) 2019 David Sherret; the dprint-core notice below, and `vendor/biome_plugin_sdk/LICENSE-dprint-core`).
- Licence: MIT OR Apache-2.0, as Biome (the full texts are in `LICENSE-MIT` and `LICENSE-APACHE` in each folder).

```text
Copyright (c) 2023-present Biome Developers and Contributors.
Copyright (c) 2020-2023 Rome Tools is Rome Tools, Inc. and its affiliates.
```

## dprint-core

- Source: <https://crates.io/crates/dprint-core> version `=0.80.0` (<https://github.com/dprint/dprint>).
- Used in: `crates/dprint-plugin-4gl`, which links it (the `wasm` feature: the plugin protocol of schema version 4) into `plugin.wasm`, and adapted in `vendor/biome_plugin_sdk/src/state.rs` (see above).
- Licence: MIT

```text
The MIT License (MIT)

Copyright (c) 2019 David Sherret

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
