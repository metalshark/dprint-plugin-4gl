# `biome_l4g_formatter`

Biome's Sage X3 4GL formatter implementation: a per-node formatter in the layout of `biome_graphql_formatter`, with a rule for each syntax node under `src/l4g/`.

The formatter indents blocks, groups declarations, splits statements one per line, wraps long statements with a leading `&`, and keeps strings, comments and ignored regions as written. An ignore comment (single or region start or end) must start its line; a region end that trails code is not paired. The comment words are chosen by `L4gIgnoreComments`: Biome's `biome-ignore format: reason` style by default, or the three configurable words of a dprint host. The words of a dprint host are the host's to check: the formatter matches the words it is given.

## Options

The options are the fields of `L4gFormatOptions`. The keys, values and defaults of the dprint plugin that sets them are in the [root README](../../README.md#configuration); they are not repeated here. `line_ending` and `trailing_newline` are Biome's own concrete types: the host settles anything that depends on the file (dprint's `newLineKind: auto`, `eofNewLine: maintain`) before it calls the formatter. Biome's `LineEnding::Auto` is the platform's line ending, never the file's.

Where a default differs by host, the plugin sets its own; change the default in the place that owns it:

| Option | Library default (`L4gFormatOptions::default`) | dprint plugin default (`resolve_config`) |
|---|---|---|
| ignore comments | Biome's `biome-ignore format: reason` | dprint's `dprint-ignore` words |
| line ending | `LineEnding::Lf` | `newLineKind`: global, else `lf`; `auto` = the last line ending of the file |
| trailing newline | `true` | `eofNewLine`: `always`; `maintain` follows the file |

Whether a file with parse errors is formatted (`formatWithErrors`) is not a formatter option: it is the host's decision (see below).

`statementsPerLine`, `continuation` and `trailingWhitespace` are fixed behaviour, not options.

## How a tree becomes text

`format_node` runs Biome's `format_node` with this crate's context, in this order:

1. `Comments::from_node`, then `Facts::read` (`facts.rs`): what the tree says once, before anything is written: the block level of every line (`block.rs`, `Shape`), the ignored and kept-verbatim ranges (`ignore.rs`), the bogus ranges and the declared names (`declared_names.rs`).
2. `Plans::read` (`plans.rs`): the layout of every line (`line.rs`), its continuation breaks (`continuation.rs`), declaration columns (`declarations.rs`, `alignment.rs`) and the blank lines between declaration groups.
3. The node rules under `src/l4g/` and the token rule write the IR line by line through `emit.rs`, which owns blank lines, comments above a line, verbatim regions and the indent shift of each line.
4. Biome's printer prints the IR.

`facts`, `block`, `plans`, `line`, `continuation`, `alignment` and `emit` are the 4GL layout engine: 4GL is line-oriented (`&` continuation, declaration columns, blank-line runs kept), so the layout is planned over the whole file before the rules write it, unlike `biome_graphql_formatter`. That is also why there is no `format_range`.

## Where to change what

| Intent | Decides (single writer) | Also reads it |
|---|---|---|
| `&` wrap and break points | `continuation.rs`, `line.rs` | `emit.rs` `write_layout`; specs `continuation/` |
| Indent, label and transaction levels | `block.rs` (`Shape`, `Run`) | `emit.rs` `shifted` |
| Declaration columns and groups | `declarations.rs`, `alignment.rs`, `plans.rs` | `emit.rs` |
| Blank lines | `emit.rs` (`Lead`: source blanks, entry blanks) | `plans.rs` `group_blank`; `max_blank_lines` |
| Ignore comments and verbatim | `ignore.rs`, `facts.rs` | `verbatim.rs`, `emit.rs` regions; plugin ignore keys |
| Keyword, function and name case | `case.rs` | options in `context.rs` |
| A new syntax node | `xtask/codegen/l4g.ungram`, then codegen | a rule under `src/l4g/`; [CONTRIBUTING](../../CONTRIBUTING.md#crates-development) |

The engine's own words: a *line* is a statement's first physical line, written at a *level* (indent count); `Shape::put` records a line's level; a `Run` is the open label and transactions while one statement list is read, and `trans` is the count of open transactions; `shifted` writes the indent change between two lines; `Lead` is what comes before a line (owed blank lines, comments *above* it, a *stray* `&` line), and `take` hands its blank lines to the line.

## Continuation lines

A statement longer than `lineWidth` continues on lines that start with `&`, with the `&` in the column of the statement. A line is broken after a comma or before a binary operator, outermost level first, and strings are never split. The text after the `&` starts at the column of the first argument of the outermost call when every piece between two break points fits the line width from that column on. Otherwise the text after the `&` starts at the statement's indent plus four columns. The code is `crates/biome_l4g_formatter/src/continuation.rs`, and the specs are in `tests/specs/l4g/continuation`.

## Formatting a file with errors

`format_node` (and `format`, which prints its result) formats whatever the tree holds. A caller that holds the parse result decides whether a file with errors is formatted at all (a missing closer or operand leaves no bogus node in the tree, so only the parse result knows), and returns it unchanged otherwise; the dprint plugin keeps that flag (`formatWithErrors`) on its own configuration. Do not gate on it inside `format_node`: a Biome-shaped host decides it in its service.

## Tests

One snapshot test per `.src` file under `tests/specs/l4g` (an `options.json` beside a spec sets its options). The test files, including the option matrix, the sweeps and the ignored corpus tests, are listed in [CONTRIBUTING.md](../../CONTRIBUTING.md#test-files).
