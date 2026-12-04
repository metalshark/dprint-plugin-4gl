# dprint-plugin-4gl

A [dprint](https://dprint.dev/) plugin that formats Sage X3 4GL (`l4g`): one WebAssembly module (`wasm32-unknown-unknown`, dprint plugin schema 4), used like any other dprint plugin.

> [!WARNING]
> **Early and experimental.** There is no release yet, and options and output may change before 1.0.
>
> **Use it with dprint only.** Biome cannot load third-party language plugins today, so the Biome-shaped crates here are a library, not a Biome plugin; nothing is endorsed by the Biome or dprint maintainers. See [L4G.md](L4G.md#biome-integration-contract).

The repository holds the 4GL syntax, factory, parser and formatter crates, the plugin crate (`crates/dprint-plugin-4gl`), the grammar and formatter stub generators and test macros vendored from Biome, and the repository tooling in `xtask`. The plugin is built and tested on every change; releases are published by GitHub Actions.

## Install

[Install](https://dprint.dev/install/) and [setup](https://dprint.dev/setup/) dprint.

The plugin is not in dprint's plugin list yet, so add it by its URL. In your project's directory with a dprint.json file, run:

```shellsession
dprint config add https://plugins.dprint.dev/metalshark/dprint-plugin-4gl-<version>.wasm
```

The tag of each [GitHub release](https://github.com/metalshark/dprint-plugin-4gl/releases) is the version, as `x.y.z`, and the release has three assets: `plugin.wasm`, `schema.json` and `SHA256SUMS`. The URL above is the form dprint's plugin site serves for a GitHub release with `plugin.wasm` and `schema.json` assets, and `dprint config update` follows `https://plugins.dprint.dev/metalshark/dprint-plugin-4gl/latest.json`.

To pin the exact module, use the release asset with its SHA-256 checksum after the `@` (the checksum is in the release notes and in `SHA256SUMS`):

```json
{
  "plugins": [
    "https://github.com/metalshark/dprint-plugin-4gl/releases/download/<version>/plugin.wasm@<sha256 of plugin.wasm>"
  ],
  "l4g": {
    "keywordCase": "title"
  }
}
```

Files with the `src` extension are formatted. Run `dprint fmt` or `dprint check`. The plugin key is `l4g`, and the schema for editor completion is `https://plugins.dprint.dev/metalshark/dprint-plugin-4gl/<version>/schema.json`.

A file is read as UTF-8: a file that is not valid UTF-8, or is larger than 4 MiB, is reported as an error and left unchanged. The plugin formats whole files only: a request for a range (`dprint fmt` on part of a file, an editor's range format) leaves the file unchanged.

## Configuration

To change the defaults, add an `l4g` section to your dprint.json, as above. The same keys are in [schema.json](schema.json), which a test keeps in step with the plugin.

| Key | Type and values | Default | Description |
|---|---|---|---|
| `locked` | `true`, `false` | `false` | Whether the configuration may be overridden or extended (a dprint key). |
| `associations` | a glob string or an array of them | none | File patterns that this plugin also formats, in addition to the `src` extension (a dprint key). |
| `lineWidth` | a number, 1 to 320 | 120 | The width at which a statement wraps onto lines that start with `&`. It is a soft limit: a trailing comment is not counted, so a line can be wider. The global `lineWidth` is used when the `l4g` key is not set. |
| `indentWidth` | a number, 0 to 24 | 2 | The columns of one indent level. The global `indentWidth` is used when the `l4g` key is not set. |
| `useTabs` | `true`, `false` | `false` | Indent with tabs. The global `useTabs` is used when the `l4g` key is not set. |
| `newLineKind` | `auto`, `lf`, `crlf` | `lf` | The line ending to write; `auto` takes the last line ending of the file, as other dprint plugins do. The global `newLineKind` is used when the `l4g` key is not set. |
| `keywordCase` | `title`, `upper`, `lower`, `keep` | `title` | The case of statement keywords (`Endif`, `ENDIF`, `endif`). |
| `functionCase` | `lower`, `upper`, `keep` | `lower` | The case of built-in function names. |
| `identifierCase` | `keep`, `declaration` | `keep` | `declaration` writes a name as it was declared; undeclared names keep their case. |
| `classCase` | `keep`, `upper` | `keep` | The case of class and alias prefixes. |
| `alignDeclarations` | `true`, `false` | `true` | Align the columns of consecutive declarations. |
| `splitDeclarations` | `true`, `false` | `false` | Put each name of a declaration on its own line. |
| `eofNewLine` | `always`, `maintain`, `never` | `always` | End the file with a line ending always, only when the input does, or never (as in dprint-plugin-json). |
| `ignoreNodeCommentText` | one word | `dprint-ignore` | The word of the comment that keeps the statement below as written. |
| `ignoreStartCommentText` | one word | `dprint-ignore-start` | The word of the comment that starts a region kept as written. |
| `ignoreEndCommentText` | one word | `dprint-ignore-end` | The word of the comment that ends that region. |
| `maxBlankLines` | a number, 0 to 100 | 1 | The largest run of blank lines kept; 0 removes every blank line the formatter does not add itself (before entries, between declaration groups). |
| `formatWithErrors` | `true`, `false` | `false` | Format a file that has parse errors. When `false`, such a file is reported as an error and left unchanged: the error gives the number of parse errors, then the line, column and message of the first ten, one per line. |

A global dprint key counts only when you set it; otherwise dprint's recommended value applies, as in dprint's own plugins. A key in the `l4g` section wins over the global one. An unknown key or an invalid value is reported as a configuration diagnostic and the default stays. A number outside its range is not clamped: the diagnostic is reported and the default is used. A bad global value is reported as the global key.

The three ignore words are each one word of letters, digits, `_` and `-`, and all different; a word the formatter could never match is reported and its default stays. `# dprint-ignore` above a statement keeps it as written, and `# dprint-ignore-start` and `# dprint-ignore-end` keep a region; the comment must start its line. There is no whole-file ignore. `ignoreNodeCommentText` is dprint-plugin-json's key; the start and end keys follow the same naming.

A statement with more than 200 binary operators in one chain, and nesting deeper than 200 levels, are parse errors: see [Known limits](L4G.md#known-limits).

## Distribution

Releases are distributed as GitHub releases only. None of the crates is published to crates.io: every manifest takes `publish = false` from the workspace, until the crates are upstreamed.

## Building, testing and contributing

The build and check commands, the test inventory, the generated code and the release steps are in [CONTRIBUTING.md](CONTRIBUTING.md): conventional commits, `main` as the only branch, and the AI assistance notice. Facts an agent must not skip are in [AGENTS.md](AGENTS.md).

## Licence

MIT OR Apache-2.0, as Biome. See `LICENSE-MIT`, `LICENSE-APACHE` and `THIRD_PARTY_NOTICES.md`; the same text is inside the module, where dprint shows it as the plugin licence.
