# AGENTS.md

Facts you must not skip, then when a change is done. Details live in [CONTRIBUTING.md](CONTRIBUTING.md); this file
only points.

## Facts

- Product: a dprint plugin, `plugin.wasm` (`wasm32-unknown-unknown`, dprint schema 4). Config key `l4g`, files `*.src`. The same module is a language plugin for the Biome fork (lint extension version 1, written with `biome_plugin_sdk`); released Biome cannot load it.
- The module imports only `dprint.host_has_cancelled`: no WASI, clocks, randomness, file system or threads (`scripts/check-wasm-guest.sh` fails otherwise).
- Input: UTF-8 only, at most 4 MiB (`MAX_FILE_BYTES`); anything else is an error and the file is unchanged.
- Parse errors: the parser keeps every diagnostic; the plugin reports the count and the first ten, and formats anyway only with `formatWithErrors`.
- Parser bounds: nesting deeper than 200 and operator chains longer than 200 are parse errors.
- Ranges: `supports_range_formatting` is false and a range request returns no change. Never format the whole file for one.
- `newLineKind: auto` is dprint's: the last line ending of the file. The formatter library takes a concrete `LineEnding`.
- Cancellation is checked between decode, parse and format (and parse, analyze and each fix pass when linting), not inside them.
- A panic or out-of-memory is a wasm trap that stops the whole dprint run: return a `FormatFailure` instead.
- Layout lives in `biome_l4g_formatter` and the rules in `biome_l4g_analyze`; dprint keys, the `linter` key, `schema.json`, the lint extension and host policy live in `dprint-plugin-4gl`.
- Pin the Biome plugin SDK by full Git revision in the workspace manifest. Use `biome_plugin_sdk::types` for the shared lint protocol.
- Never edit `**/generated/**`; run the codegen commands. Touch `tests/spec_tests.rs` after adding or deleting a fixture.
- No site or customer names, code or data anywhere: the pre-push scanner and CI refuse them.
- Git history is the changelog. There is no `CHANGELOG.md`, `ARCHITECTURE.md` or `DECISIONS.md`; an ADR is one file under `docs/adr/`.
- When you don't know, say so; don't guess a Sage keyword's status (cite Sage's pages, see [L4G.md](L4G.md)).

## Done when

1. The commands in [Checks](CONTRIBUTING.md#checks) that your change touches pass, run locally: always `cargo fmt`,
   clippy (native and wasm) and the tests; the wasm build and both `scripts/check-*` scripts for plugin changes;
   both codegen commands for grammar changes, with no diff under `generated`.
2. Snapshots changed only where you meant them to (`cargo insta review`, never by hand).
3. Behaviour changes update the docs in the same change: README configuration table, `schema.json`, formatter README.
4. Commits are conventional (`feat:`, `fix:`, …), one topic each.
5. Finish the work, or stop with the failing check named and its output. A plan or a TODO list is not done.
