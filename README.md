# dprint-plugin-4gl

A [dprint](https://dprint.dev/) plugin that formats Sage X3 4GL (`l4g`): one WebAssembly module (`wasm32-unknown-unknown`, dprint plugin schema 4), used like any other dprint plugin. The same module is a language plugin for [our Biome fork](https://github.com/metalshark/biome), which formats with it and runs its lint rules (see [Biome](#biome)).

> [!WARNING]
> **Early and experimental.** There is no release yet, and options and output may change before 1.0.
>
> **Biome means the fork.** Released Biome loads only lint plugins, not language plugins; the fork's plugin host loads this module, built with the [Biome plugin SDK](https://github.com/metalshark/biome-plugin-sdk). Nothing here is endorsed by the Biome or dprint maintainers. See [L4G.md](L4G.md#biome-integration-contract).

The repository holds the 4GL syntax, factory, parser, formatter, semantic model and analyzer crates, the plugin crate (`crates/dprint-plugin-4gl`), the grammar and formatter stub generators and test macros vendored from Biome, and the repository tooling in `xtask`. The plugin is built and tested on every change; releases are published by GitHub Actions.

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
| `linter` | an object | none | The lint rules Biome runs (see [Biome](#biome)). dprint does not lint: it only checks that the value is an object, and the formatting is the same with or without it. It is not in the resolved configuration dprint prints. |

A global dprint key counts only when you set it; otherwise dprint's recommended value applies, as in dprint's own plugins. A key in the `l4g` section wins over the global one. An unknown key or an invalid value is reported as a configuration diagnostic and the default stays. A number outside its range is not clamped: the diagnostic is reported and the default is used. A bad global value is reported as the global key.

The three ignore words are each one word of letters, digits, `_` and `-`, and all different; a word the formatter could never match is reported and its default stays. `# dprint-ignore` above a statement keeps it as written, and `# dprint-ignore-start` and `# dprint-ignore-end` keep a region; the comment must start its line. There is no whole-file ignore. `ignoreNodeCommentText` is dprint-plugin-json's key; the start and end keys follow the same naming.

A statement with more than 200 binary operators in one chain, and nesting deeper than 200 levels, are parse errors: see [Known limits](L4G.md#known-limits).

## Biome

The fork of Biome at <https://github.com/metalshark/biome> loads the same `plugin.wasm` as a language plugin: `biome format` formats `.src` files with the keys above, `biome lint` runs the rules of `biome_l4g_analyze` and reports syntax errors, and `biome lint --write` (or `check --write`) applies fixes or, with `--suppress`, adds suppression comments. Add the module to `plugins` in `biome.json`; the formatter keys and `linter` go under `options`:

```json
{
  "plugins": [
    {
      "path": "./plugins/plugin.wasm",
      "checksum": "<sha256 of plugin.wasm>",
      "options": {
        "keywordCase": "title",
        "linter": {
          "rules": {
            "recommended": true,
            "style": { "noCommentedCode": "off" },
            "security": {
              "noSqlExec": "error",
              "noHardCodedLocation": { "level": "warn", "options": { "folderNames": ["DATA"] } }
            },
            "complexity": {
              "noLongSubprogram": { "level": "info", "options": { "maxStatements": 200, "maxDepth": 6 } }
            }
          }
        }
      }
    }
  ]
}
```

- `linter.rules` has Biome's shape. `recommended` (default `true`) runs the rules marked recommended; a group (`complexity`, `correctness`, `nursery`, `performance`, `security`, `style`, `suspicious`) takes a level for all its rules or an object of rules, with its own `recommended`; a rule takes a level, or `{ "level": ..., "options": { ... } }`. The levels are `off`, `on` (the rule's own severity), `info`, `warn` and `error`. A rule set by name wins over its group, and a group set to a level wins over `recommended`.
- The [analyzer README](crates/biome_l4g_analyze/README.md) lists the rules, options and [SQL Server and Oracle dialect detection](crates/biome_l4g_analyze/README.md#sql-analysis); each diagnostic links to its rule there. Use `biome lint --only=l4g/style/noUnusedLocals file.src` to select a rule or `--skip=l4g/style/noUnusedLocals` to exclude it. Suppression comments omit `l4g`: `# biome-ignore lint/<group>/<rule>: reason`, with `biome-ignore-all` and `biome-ignore-start` / `biome-ignore-end`.
- A wrong key, level or option inside `linter` does not stop the plugin: that part is left out and Biome is told through the plugin's configuration issues, which name the path and the keys that are known there. A `linter` that is not an object is a configuration error, as any bad formatter key is.
- Biome's `formatter` settings `lineWidth`, `indentStyle`, `indentWidth` and `lineEnding`, and those an `overrides` entry sets for a file, reach the plugin as dprint's global keys do. `formatter.formatWithErrors` sets `formatWithErrors` when the plugin option is unset. `formatter.trailingNewline` does not reach it: `eofNewLine` has three values, not two.
- `plugins[].linter.enabled`, `formatter.enabled` and `assist.enabled` switch the plugin's tools in Biome; the plugin has no assist actions. No rule has a fix yet, so fixing only adds suppression comments.
- Ranged lint fixes select only diagnostics touching the requested ranges. Consecutive commented-out statements can all be suppressed in one request. The fix adds one comment per rule above each affected line, using the file’s last line ending. Both inline and whole-file suppression actions preserve a leading UTF-8 byte order mark and replace each line break in the supplied reason with a space.
- For plain whole-file syntax checks, `maxDiagnostics` limits the diagnostics returned while preserving the error flag even at zero. For lint actions it limits which diagnostics receive actions. It never limits fixes applied.
- A script the platform generates (a file name starting with `W`, or a comment containing `Publication d'un web-service` within the first 800 bytes, excluding suppression comments) gets no rule diagnostics; its syntax errors are still reported.
- Syntax errors are diagnostics of category `parse`. The 4 MiB limit, the UTF-8 requirement and cancellation between phases apply to linting as to formatting; a failure is an error for the file, never a crash of the run. Under the fork's 256 MiB limit per call, Biome formats files of up to about 2.4 MiB and lints files of up to 4 MiB of ordinary code; code made only of very short statements reaches the limit sooner, at about 0.75 MiB for formatting (see [Lint memory](CONTRIBUTING.md#lint-memory)).

## Distribution

Releases are distributed as GitHub releases only. None of the crates is published to crates.io: every manifest takes `publish = false` from the workspace, until the crates are upstreamed.

## Building, testing and contributing

The build and check commands, the test inventory, the generated code and the release steps are in [CONTRIBUTING.md](CONTRIBUTING.md): conventional commits, `main` as the only branch, and the AI assistance notice. Facts an agent must not skip are in [AGENTS.md](AGENTS.md).

## Licence

MIT OR Apache-2.0, as Biome. See `LICENSE-MIT`, `LICENSE-APACHE` and `THIRD_PARTY_NOTICES.md`; the same text is inside the module, where dprint shows it as the plugin licence.
