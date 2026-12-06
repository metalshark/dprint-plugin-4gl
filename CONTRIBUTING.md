# Contributing

This repository holds a WebAssembly plugin that formats Sage X3 4GL in [dprint](https://dprint.dev/) (Biome cannot
load it; see the README warning). It follows Biome's own contribution rules where they apply to a small Rust
workspace, so a contributor who knows [Biome's CONTRIBUTING.md](https://github.com/biomejs/biome/blob/main/CONTRIBUTING.md)
will find the same conventions here. Agents: read [AGENTS.md](AGENTS.md) first.

## AI assistance notice

> [!IMPORTANT]
>
> If you use **any kind of AI assistance** to contribute here, you must disclose it in the pull request.

Say which tool you used and how far it went, for example: "This PR was written primarily by an AI coding assistant."

AI assistance is not always right, even when it is used with care. Please do not use AI to write pull request descriptions or messages to maintainers:
long or low-signal text slows the review down. Pull requests that appear to break this rule may be
closed.

## No site or customer material

This repository is public. Never add source code, table, field, script or folder names, data, company
names or partner names that come from a real site or customer. Fixtures are small synthetic snippets with
neutral names, or the language vendor's published standard names. A pre-push check refuses commits that
add such names. Install it once after clone:

```shell
cp scripts/pre-push .git/hooks/pre-push && chmod +x .git/hooks/pre-push
```

Optional: copy `scripts/denylist-terms.example.txt` to `scripts/denylist-terms.txt` (untracked) and add forbidden terms. CI runs the same scanner over every pull request and over the tracked files.

To check a real-source corpus kept outside the repository, see [Corpus tests](#corpus-tests).

## Asking questions and reporting bugs

Open a [GitHub discussion](https://github.com/metalshark/dprint-plugin-4gl/discussions) for questions and
proposals. Use the [issue tracker](https://github.com/metalshark/dprint-plugin-4gl/issues) for bugs, with a
minimal neutral input that reproduces the problem. Problems in Biome itself belong in the
[Biome repository](https://github.com/biomejs/biome/issues).

## Getting started

You need the pinned Rust toolchain from `rust-toolchain.toml`, which [rustup](https://rustup.rs) installs
on first use, together with the `wasm32-unknown-unknown` target it lists. If your rustup cannot add the target to the pinned
toolchain, build with another install of the same compiler version that has it.

```shell
git clone https://github.com/metalshark/dprint-plugin-4gl
cd dprint-plugin-4gl
cargo test
```

A plain `cargo test` covers the product crates (the default members); `--workspace` also builds the codegen and repository tools.

## Building the plugin

```shell
cargo build --profile wasm --locked --target wasm32-unknown-unknown -p dprint-plugin-4gl --features wasm
```

The module is `target/wasm32-unknown-unknown/wasm/dprint_plugin_4gl.wasm`; a release names it `plugin.wasm`. The `wasm` profile (`opt-level = "s"`, LTO, `panic = "abort"`) is used for this build only, so native release builds and tests keep the release defaults.

`scripts/check-wasm-guest.sh <module>` downloads the pinned wasm-tools (checksum verified), validates the module, and fails when it imports anything but `dprint.host_has_cancelled`, lacks a schema-4 export, has a start function or grows past its size budget. `scripts/check-dprint-plugin.sh <module>` downloads the pinned dprint release (checksum verified, nothing installed), formats the formatter spec fixtures and the plugin specs through the module, compares them with the snapshots, and runs the configuration and file error cases:

```shell
bash scripts/check-wasm-guest.sh target/wasm32-unknown-unknown/wasm/dprint_plugin_4gl.wasm
bash scripts/check-dprint-plugin.sh target/wasm32-unknown-unknown/wasm/dprint_plugin_4gl.wasm
```

What dprint sees for each kind of input:

| Input or situation | The host sees |
|---|---|
| Not UTF-8, or over 4 MiB (`MAX_FILE_BYTES`) | an error message; the file is unchanged |
| Parse errors, `formatWithErrors` false | an error with the count and the first ten as `line:column: message` |
| A range request (`format_range`, editor range format) | no change |
| The host cancels | an error between phases (decode, parse, format); a phase itself runs to its end |
| A panic or running out of memory | a wasm trap: no message, and dprint stops the run |

A successful format depends only on the bytes and the resolved configuration. The module stays `wasm32-unknown-unknown` on dprint's schema 4: no WASI, no clocks, randomness or file system, no Component Model, until dprint's plugin loading needs them; and no threads inside one format, since dprint already formats files in parallel.

## Checks

Before you open a pull request, run what the CI runs:

```shell
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo clippy --locked -p dprint-plugin-4gl --features wasm --target wasm32-unknown-unknown -- -D warnings
cargo test --workspace --all-features --locked
cargo test --locked --release -p biome_l4g_formatter --test robustness --test option_matrix
cargo test --locked --release -p biome_l4g_parser --test properties --test depth
cargo build --profile wasm --locked --target wasm32-unknown-unknown -p dprint-plugin-4gl --features wasm
bash scripts/check-wasm-guest.sh target/wasm32-unknown-unknown/wasm/dprint_plugin_4gl.wasm
bash scripts/check-dprint-plugin.sh target/wasm32-unknown-unknown/wasm/dprint_plugin_4gl.wasm
cargo deny check
cargo run --locked -p xtask_codegen -- grammar
cargo run --locked -p xtask_codegen -- formatter
scripts/pre-push.test.sh
scripts/release.test.sh
scripts/lint.sh
RUSTDOCFLAGS='-D warnings' cargo doc --locked --workspace --no-deps
```

After the two `xtask_codegen` commands, `git status` must show no change to the generated folders. `--locked` makes cargo fail when `Cargo.lock` would change, as CI does. `--all-features` turns on the plugin's `wasm` feature, which builds its handler. `cargo test --workspace` includes the documentation tests. The release-mode runs are the full sweeps; a debug run of the same tests stops a word short. `scripts/lint.sh` runs actionlint over the workflows and shellcheck over the scripts, and `scripts/pre-push --tree` is the text scanner over every tracked file.

### Continuous integration

CI runs the Checks block above; see `.github/workflows/ci.yml` for the operating systems (the slow `every_short` sweeps run on Linux only) and the release-mode clippy on `main`. `cargo deny check` reads `deny.toml` (advisories, licences, duplicate versions, sources). The versions of dprint, wasm-tools, actionlint and shellcheck in `scripts/` are bumped by hand with the SHA-256 of each release archive in the same edit; Renovate does not manage them, the `biome_*` crates or `dprint-core`.

### Test files

One inventory; the crate READMEs link here.

- `crates/biome_l4g_parser/tests`:
  - `spec_tests.rs` makes one test per fixture in `l4g_test_suite/ok` (must parse cleanly) and `l4g_test_suite/err` (must give a diagnostic); `spec_test/mod.rs` runs each one and snapshots the input, the syntax tree and the diagnostics.
  - `coverage.rs`: every node kind appears in a snapshot, `ok` and `err` have the same folders, fixture names are snake case, and every fixture has a snapshot.
  - `properties.rs`: sweeps of short strings, keyword strings and junk beside every verb stay lossless and keep the tree invariants, no diagnostic is dropped, diagnostics are in source order, and the continuation is found among the trivia.
  - `depth.rs`: deeply nested input and long chains stop at the parser's limits without overflowing a small stack.
  - `corpus.rs` is ignored (see [Corpus tests](#corpus-tests)). `fixtures`, `invariants` and `support` are shared helpers.
- `crates/biome_l4g_formatter/tests`:
  - `spec_tests.rs` makes one test per fixture in `specs/l4g` (an `options.json` beside a fixture sets its options); `spec_test.rs` runs it.
  - `option_matrix.rs`: every spec input under every option pass stays idempotent and keeps its tokens and comments.
  - `robustness.rs`: a sweep of short strings of words, marks and line ends, formatted as if the file had no errors, never panics, and a string that parses cleanly formats stably. `L4G_SWEEP_ALL=1` lists every failing input instead of stopping at the first.
  - `chain.rs`: a chain at the operator limit formats on a small stack, and one over it is kept as written.
  - `corpus.rs` is ignored. `common` is shared.
- `crates/biome_l4g_semantic`: the unit tests in `src/tests.rs` build the model of small scripts and check bindings, references, aliases and tables, labels and calls, SQL, taint and that a large script builds in linear time; the other unit tests in `src` cover the SQL tokeniser, secret names and the assembled text. `tests/corpus.rs` is ignored; it shares the parser's `fixtures` and `support/report.rs`.
- `crates/biome_l4g_analyze/tests`: `spec_tests.rs` makes one test per fixture in `specs/<group>/<rule>` (the rule alone runs on it; a `<fixture>.options.json` beside it holds the rule's options) and in `suppression/<group>/<rule>` (suppression comments, with the suppression actions shown); `spec_test/mod.rs` runs each one and snapshots the input and the diagnostics. A fixture must parse cleanly, and one named `valid` must say `should not generate diagnostics` in a comment. `corpus.rs` is ignored; it shares the parser's `fixtures` and `support/report.rs`. The unit tests in `src` cover the registry, the semantic service, the SQL checks and suppression comments with a test-only rule, and run every rule on a large generated script under a time bound.
- `crates/dprint-plugin-4gl/tests`: `test.rs` runs the spec files in `specs` (dprint-development format, as in dprint-plugin-json), which pin the configuration keys; `schema.rs` keeps the hand-written `schema.json` in step with the configuration; `chain.rs` checks the error value and message for a chain over the limit; `limits.rs` feeds hostile input (a run of `Trbegin` past the nesting limit, a file of junk, NUL bytes, huge names, stray carriage returns) and expects an error value or a bounded output. The unit tests in `src` cover the handler (a range request, oversize and non-UTF-8 input, plugin info) and cancellation at each phase.

### Corpus tests

The corpus tests read every `.src` file under a folder outside the repository (real scripts are not redistributable). They are ignored in a normal run, never run in CI, and fail when `L4G_CORPUS_DIR` is not set. Each file is checked, then the test fails with a summary of counts by category and the top causes; `L4G_CORPUS_REPORT=<file>` also writes the per-file TSV. Keep one folder per source and the original file names.

```shell
L4G_CORPUS_DIR=<folder> L4G_CORPUS_REPORT=<report.tsv> cargo test --release -p biome_l4g_parser -p biome_l4g_formatter -p biome_l4g_semantic -p biome_l4g_analyze --test corpus -- --ignored
```

The parser test also reads `L4G_CORPUS_KNOWN_FAILURES`, a file that lists the paths expected to fail. The formatter test also reads `L4G_CORPUS_SNAPSHOT_DIR`: for every file and every option pass of `option_matrix.rs` it writes the output to `<dir>/<pass>/<path>` when that file is missing, and otherwise compares it and reports "output changed" on a difference, so two builds can be compared byte for byte. It prints how many outputs were written and compared. The semantic test builds the model of every UTF-8 file, reports a panic as a finding, and prints the totals of the models (units, bindings, references, aliases, calls, SQL statements). The analyzer test runs every rule with its default options on every UTF-8 file, reports a panic as a finding, and prints the number of diagnostics of each rule.

The last run over a private corpus of 38,763 `.src` files: 91 are not valid UTF-8 and are rejected, and of the 38,672 UTF-8 files 38,665 pass and 7 are broken source that does not parse; the semantic model builds for every UTF-8 file. Names and paths stay out of the repository.

## Crates development

The language crates follow Biome's layout, one set per language: `biome_l4g_syntax`, `biome_l4g_factory`, `biome_l4g_parser`, `biome_l4g_formatter`, `biome_l4g_semantic` and `biome_l4g_analyze`, as `biome_graphql_*` and the other small languages are laid out. Read Biome's guides first:
[parser](https://github.com/biomejs/biome/blob/main/crates/biome_parser/CONTRIBUTING.md),
[formatter](https://github.com/biomejs/biome/blob/main/crates/biome_formatter/CONTRIBUTING.md) and
[Crates development](https://github.com/biomejs/biome/blob/main/CONTRIBUTING.md#crates-development).

- **Grammar and generated code.** `xtask/codegen/l4g.ungram` is the grammar. Run `cargo run -p xtask_codegen -- grammar` for the syntax and factory crates (`src/generated`) and `cargo run -p xtask_codegen -- formatter` for the formatter's `src/generated.rs`, `mod.rs` files and stubs, with the repository toolchain's `bin` folder first on the `PATH`. Never edit generated files. A new node needs a node rule under `crates/biome_l4g_formatter/src/l4g/` (the formatter command creates a verbatim stub); it never overwrites a hand-written rule, and it stops before it deletes a file that does not carry its header.
- **Error nodes.** Invalid code is kept in a `L4gBogus*` node inside the variant that owns it, and the formatter writes a bogus node verbatim.
- **Tests.** A parser fixture is a `.src` file under `crates/biome_l4g_parser/tests/l4g_test_suite/ok` or `err`; a formatter fixture is a `.src` file under `crates/biome_l4g_formatter/tests/specs/l4g`; a lint fixture is a `.src` file under `crates/biome_l4g_analyze/tests/specs/<group>/<rule>`. `tests_macros::gen_tests!` in `tests/spec_tests.rs` makes one test per file (touch `tests/spec_tests.rs` after you add or delete a fixture, because the macro does not expand again otherwise). Each file has an [insta](https://insta.rs) snapshot beside it named `<file>.snap` (for example `call.src.snap`). Review changes with `cargo insta review`; never edit a snapshot by hand.
- **Plugin configuration.** `schema.json` is written by hand, as in dprint's own plugins; `crates/dprint-plugin-4gl/tests/schema.rs` fails when it and the plugin's keys differ.
- **Dependencies.** Biome crates and `dprint-core` are pinned with exact `=` versions in the workspace `Cargo.toml`, and CI builds with `--locked`; upgrading either is a reviewed change, never a lock refresh. `biome_formatter` is used without its default `deserialize` feature (`biome_deserialize` and its macros), which the plugin does not need, and with `diagnostics` and `rowan`. `biome_diagnostics_categories` is replaced by the copy in `patches/`, which adds the lint rule categories (see [patches/README.md](patches/README.md)). Every crate takes `publish = false` from the workspace: nothing is published on crates.io until the crates are upstreamed.
- **Repository tool.** `cargo xtask write-dprint-fixtures --out <dir>` writes the fixtures that `scripts/check-dprint-plugin.sh` runs through the module.
- **Moving to a new Biome release.** Bump every `biome_*` pin together; re-vendor `xtask/codegen`, `xtask/ungrammar` and `crates/tests_macros` from the release commit and record it in `THIRD_PARTY_NOTICES.md`; run both codegen commands and the Checks; drop the copied `AsFormat`/`IntoFormat` block in the formatter's `lib.rs` and `verbatim.rs` if Biome now exports them.
- **Spelling.** Repository docs and new comments use British spelling (`behaviour`, `licence`); names that mirror Biome or dprint APIs keep theirs. Do not respell existing text in bulk.

Who owns what, so a change lands in one place:

| Concern | Lives in | Aligned with |
|---|---|---|
| Syntax, parse, format IR, grammar | `biome_l4g_*` | Biome's language crates (`biome_graphql_*`) |
| Layout (wrapping, blank lines, columns, case) | `biome_l4g_formatter` (see its [README](crates/biome_l4g_formatter/README.md#how-a-tree-becomes-text)) | 4GL only |
| Config keys, globals, `schema.json`, wasm handler, error text | `dprint-plugin-4gl` | dprint's plugins (json, typescript, markdown) |
| Ignore-comment matching / validation of the words | formatter (`L4gIgnoreComments`) / plugin (`get_ignore_comments`) | host-supplied words |
| `formatWithErrors`, `newLineKind: auto`, `eofNewLine: maintain` | the host: plugin `Configuration` and `format_text` | dprint plugins; Biome's service in a fork |

## Commit messages

Commits follow the [conventional commit specification](https://www.conventionalcommits.org/en/v1.0.0-beta.2/),
as Biome does. The supported prefixes are:

- `build:`, a change that affects the build system or external dependencies
- `chore:`, project housekeeping
- `ci:`, a change that affects CI
- `docs:`, a documentation update
- `feat:`, a new feature
- `fix:`, a bugfix
- `perf:`, project performance
- `refactor:`, refactor of the code without change in functionality
- `release:`, release of a new version
- `revert:`, revert a previous change
- `test:`, a test update

```txt
feat(parser): parse a new kind of statement
fix: fix an unhandled error
docs: fix a link
test(formatter): add more cases for blank lines
```

The subject does not start with an uppercase letter and does not end with `...` or an ellipsis. The `Lint Pull Request Titles`
workflow checks the pull request title; correct the title if it fails.

## Pull requests

`main` is the only branch. Send every pull request to it, with a conventional commit title, because the title becomes the commit
message of the squashed commit. Keep pull requests small and focused on one topic.

## Changelog

Git history is the changelog: there is no changelog file. A release's notes are the `feat`, `fix`, `perf`, `revert`
and breaking (`!`) commit subjects since the previous release, so write the pull request title (the squashed
commit's subject) for a user.

## Documentation

If a pull request adds or changes behaviour, update the documentation in the same pull request.

## Releasing

Releases are made from `main` by the maintainer, in the form dprint's plugin registry
(plugins.dprint.dev) needs: a tag `x.y.z` (no leading `v`, and no dash, so no pre-release suffix), assets
named exactly `plugin.wasm` and `schema.json` with a `SHA256SUMS` file beside them, and no tag or asset
ever replaced or moved, because the registry caches a URL for good. A bad release is superseded by the next
patch version, never rewritten. Rehearse with a pull request build, never with a pre-release tag.

1. In a normal pull request to `main`, raise `version` under `[workspace.package]` in `Cargo.toml` (and `Cargo.lock`
   with `cargo check`). Version `0.0.0` is never released.
2. Merge it. The `Release` workflow starts on the push to `main` that changes `Cargo.toml` (or by hand), and its first
   job waits for the CI run on the same commit: a CI run that failed, or no run within five minutes, stops the release.
   A later push cancels the CI run of an earlier commit, which stops the release of that commit; run the workflow by
   hand on the commit that is kept if it did not change `Cargo.toml`.
3. The next job reads the version with `scripts/release.sh`. It fails on a version that is not `x.y.z`. It makes no
   release, and the run still passes, when the version is `0.0.0` or its tag already exists.
4. The build job builds the `wasm32-unknown-unknown` plugin, runs it in dprint on the spec fixtures, writes the tag into
   the `$id` of the release copy of `schema.json`, writes `SHA256SUMS`, and attests the provenance of `plugin.wasm`
   and `schema.json`.
5. The publish job waits for the `release` environment to be approved by the maintainer. On approval it checks again that the
   tag does not exist (and fails if it does), verifies `SHA256SUMS`, and creates the GitHub release `<version>` (and the tag)
   from that commit as a draft with `plugin.wasm`, `schema.json` and `SHA256SUMS`, then publishes it. The notes are the
   user-facing commits since the previous release and the install instructions from `scripts/release.sh notes`, with
   the checksum.
