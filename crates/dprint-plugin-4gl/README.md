# `dprint-plugin-4gl`

The dprint host for the 4GL crates: it turns a `dprint.json` section into formatter options, formats one file, and is built into the `plugin.wasm` dprint loads. Users read the [root README](../../README.md); this page is for contributors. The layout follows [dprint-plugin-json](https://github.com/dprint/dprint-plugin-json).

| Module | Does |
|---|---|
| `configuration.rs` | `resolve_config`: dprint's keys and globals into `Configuration` (the formatter's `L4gFormatOptions` plus this host's `newLineKind`, `eofNewLine` and `formatWithErrors`), with a diagnostic per bad key. `schema.json` at the repository root is written by hand and `tests/schema.rs` keeps it in step. |
| `format_text.rs` | `decode` (UTF-8, at most `MAX_FILE_BYTES`) and `format_text` (parse, the parse-error policy, the line ending and final newline settled for the file, format). Every failure is a `FormatFailure` value, never a panic. |
| `wasm_plugin.rs` | The `SyncPluginHandler`: plugin info, licence text, and `format`, which answers a range request with no change and checks the host's cancellation between phases. Built only with the `wasm` feature. |

Layout decisions (wrapping, blank lines, case) belong in `biome_l4g_formatter`, not here. Two names are this crate's own on purpose: `format_text` (dprint's name for the entry point, unlike the formatter's Biome-shaped `format` and `format_node`) and `FormatFailure` (a matchable error value; `dprint_core::plugins::FormatError` is what the handler returns).

The ignore keys are `ignoreNodeCommentText` (as dprint-plugin-json) and `ignoreStartCommentText` / `ignoreEndCommentText` (the same naming), rather than dprint-plugin-markdown's `*Directive` keys, because a 4GL ignore is a comment.

The tests are listed in [CONTRIBUTING.md](../../CONTRIBUTING.md#test-files); the module itself is checked by `scripts/check-wasm-guest.sh` and `scripts/check-dprint-plugin.sh` (see [Building the plugin](../../CONTRIBUTING.md#building-the-plugin)).
