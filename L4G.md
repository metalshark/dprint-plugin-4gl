# Sage X3 4GL (`l4g`) in this repository

Public language notes for the dprint plugin and the Biome-shaped crates here. This is not a Sage manual. Authoritative keyword status and instruction pages live on Sage's developer site; this file only records what **this** repository parses, formats and tests.

Names: **4GL** is the language family (Sage X3 script); **l4g** is this implementation's language id (the dprint key `l4g`, Biome's naming `L4g*`); **`biome_l4g_*`** are the Biome-shaped crates, named for the upstream path on purpose; **`dprint-plugin-4gl`** is the wasm host crate and the product; **`.src`** is the file extension.

## Official Sage references

Use the [keyword glossary](https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/x3script-keywords-glossary.md) to check reserved words and their status. Sage’s [4GL reference](https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl.md) groups the [instructions](https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/instructions.md), [functions](https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/functions.md) and [system variables](https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/variables.md).

## Supported syntax (overview)

The grammar is `xtask/codegen/l4g.ungram`. In short the crates accept:

- Scripts made of entries: `Subprog`, `Funprog`, methods and `$LABEL` sections, ended with `End` where the language requires it.
- Declarations: `Local`, `Global`, `Const`, `Value`, `Variable`, typed names, arrays, `File` / `Mask` / `Instance` forms used in fixtures.
- Control flow: `If` / `Then` / `Else` / `Endif`, `For`, `While` / `Wend`, `Repeat` / `Until`, `Case` / `When` / `Endcase`, `Break`.
- Calls: `Call`, `Func`, `Gosub`, `Goto`, `Return`, `Onerrgo`.
- Database-shaped statements present in the grammar and fixtures (`Read`, `Write`, `Update`, `Delete`, `Link`, `Trbegin`, `Commit`, `Rollback`, `Execsql`, and related clauses).
- Expressions: arithmetic and comparison operators, `And` / `Or` / `Xor` / `&`, string and date literals, field references `[class:]name`, function calls.
- Comments starting with `#`, and statement continuation when the next line starts with `&`.
- Several statements on one physical line separated by `:`, as in Sage examples.

Case of keywords is insignificant for recognition. The formatter can rewrite keyword and function case through options; see the root [README](README.md#configuration).

## Operators

Binding powers live in `crates/biome_l4g_parser/src/operators.rs`, which holds the table and points here for the evidence. From the loosest to the tightest: `..`; `or`, `|`, `xor` and `?`; `and` and `&`; the comparisons; `;` (it joins the parts of a key); `+` and `-`; `*`, `/` and `%`; `^`. Wrong values change the tree, not the printed text, because the formatter keeps every operator as written.

- Sage's function pages for `and`, `or`, `xor` and `not` confirm that `and`/`&`, `or`/`|` and `xor`/`?` are operators, written as words or symbols. They state no priority. `~=` is the `Link` token, not an expression operator.
- Real code decides these: a comparison binds tighter than the logical operators; `&` binds tighter than `|`; `..` binds looser than arithmetic and does not chain; binary operators group from the left (`left$(T, len(T)-1-len(S))` only cuts a suffix if it reads `(len(T)-1)-len(S)`). The fixtures in `crates/biome_l4g_parser/tests/l4g_test_suite/ok/operators/` pin them.
- Not decided by any page or real code: `xor` and `?` against `or` (the table gives the three one level), `and` against `or` when mixed without brackets (real code always brackets such a mix), `^` against `*` (`2*3^2` does not occur). They follow the usual convention.

## Testing

The fixtures, test files and corpus tests are described in [CONTRIBUTING.md](CONTRIBUTING.md#test-files). The parser fixtures are in `crates/biome_l4g_parser/tests/l4g_test_suite/` (`ok/` and `err/`) and the formatter fixtures in `crates/biome_l4g_formatter/tests/specs/l4g/`. Fixture paths are resolved from `CARGO_MANIFEST_DIR` at run time so a checkout rename does not break unrebuilt absolute paths.

## Known limits

- Custom site scripts, table names and customer vocabulary are out of scope for this public repository.
- Some operator rules are not decided by any Sage page or real code (see [Operators](#operators)). Prefer Sage's pages when behaviour is disputed.
- Safety bounds, none of them stated by Sage: nesting (blocks, parentheses, calls and `Not`) deeper than 200 levels, and a chain of more than 200 binary operators, each end in one bogus node and one diagnostic ("Nesting is deeper than 200 levels." and "An operator chain is longer than 200 operators."). The longest chain in real scripts has under 80 operators.
- The parser returns every diagnostic of a file, in source order, with no cap. The dprint plugin reports the number of them and the first ten.
- The dprint plugin formats UTF-8 files of up to 4 MiB (about 30 times the largest real script); a larger file is an error and is left unchanged, because formatting needs a few hundred bytes of wasm memory per byte of input. It formats whole files only: a range request leaves the file unchanged.
- A `&` that ends a line whose next line starts with `&` is the logical and (real code, 63 files); the leading `&` is the continuation. A trailing `&` with no leading one on the next line is read as a continuation (no script writes it).
- A date literal is three digit groups split by `/`, blanks allowed (`[0 / 0 / 0]`); there is no time literal. `F(1)(2)` and `1..2..3` are errors in expressions.
- Released Biome cannot load this module; the Biome fork can (see the root [README](README.md#biome)). No rule has a fix yet, so `fix_all` only adds suppression comments.

## Semantic model

`biome_l4g_semantic` reads a parsed script into units (the main body, each label block, and each `Subprog`, `Funprog`, `Fmethod` and `Method`), the names each unit declares and reads, file aliases and the tables behind them, the statements that read and write those tables, labels, calls and jumps, the SQL text of `Execsql` and `For ... Sql`, and the names that hold input (unit parameters and what is assigned from them) or credentials. The per-node questions it asks (what a bracket names, which alias a statement uses) are helpers in `biome_l4g_syntax::syntax_ext`; how a script splits into units and where a call goes are answered in the semantic crate.

- Name resolution is lenient: a name the main body declares is visible in every unit, and a label outside every program unit sees the names of the program units that jump to it. Jumps are followed as groups, not paths: the program units and labels that local jumps link form one group, and such a label sees the names of every program unit in its group, so when two units jump to one shared label, every label either of them reaches sees the names of both. This keeps the model linear in the size of the script.
- The main body, and a label outside every program unit that no program unit reaches (jumps followed in their direction), run in the scope of whoever enters the script: a supervisor action such as `$OUVRE`, or a label another script enters with `Gosub LABEL From SCRIPT`. A `Gosub` "shares all the local context with the calling script" ([`Gosub`](https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/instructions/gosub.md)), and a `Local` persists until `End` ([`Local`](https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/instructions/local.md)), so such code sees the caller's locals, and a `Local` it declares lives on for the next label entered. `SemanticModel::runs_in_caller_scope` tells a rule which units these are.
- An assignment to an undeclared name creates a local: Sage's [`Call`](https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/instructions/call.md) example assigns `I=316` in a `Subprog` with no declaration. The platform's system variables (the keyword glossary's "System variables or methods") resolve without a declaration or an `[S]`.
- A declaration with no scope word (`Integer N`) is read as a `Local`; no Sage page settles its class.
- Not modelled: `Onevent` and `Onkey` handlers (their names are not variables, and they are not calls), `Call =EXPRESSION`, the columns and alias of `Local File (...) From Variable`, and the aliases of form controls.
- The SQL text of an `Execsql` or `For ... Sql` that names a variable is assembled from the assignments to it in the same program unit written before the statement, from the last one that sets it afresh; an assignment to one element of an array adds to the text. A label outside every program unit runs in the main body's scope, so the main body's earlier assignments start its text unless the label sets the variable afresh. Variable pieces become placeholders. Assembly checks the 4 KiB threshold before each assignment and keeps the whole assignment that crosses it. A single literal can therefore exceed 4 KiB. `noLongSqlStatement` counts characters in the trimmed result.
- The SQL tokeniser tracks parenthesis depth, separates strings and comments from keywords, and reads table names. See the [SQL Server and Oracle syntax references](crates/biome_l4g_analyze/README.md#sql-dialect-references) for the dialects the analyser recognises.

## Lint rules

`biome_l4g_analyze` has rules in seven groups: `complexity` (long SQL, long subprograms), `correctness` (dead code, transactions, `fstat` checks, `WHERE` on writes), `nursery` (SQL Server and Oracle portability), `performance` (reads and SQL that scan or repeat), `security` (SQL built from input, dynamic `evalue`, system commands, hard-coded locations, secrets in output), `style` (naming, commented code, unused names) and `suspicious` (`= NULL`, swallowed errors, misspelt assignments, missing handlers). The crate [README](crates/biome_l4g_analyze/README.md) describes each rule in a line, under a heading that the rule's diagnostic links to. The rules read the syntax tree and the [semantic model](#semantic-model). dprint does not lint; the plugin offers the rules to the Biome fork through the lint extension (`lint`, `fix_all`), configured by the `linter` key (see the root [README](README.md#biome)).

- Run: `analyze(root, filter, options, emit_signal)`; `AnalysisFilter::default()` runs every rule, and `RuleFilter::Rule(group, rule)` in `enabled_rules` runs one. Set the file path in the options so `is_generated` can [skip generated scripts](README.md#biome). A rule's options are the structs in `biome_l4g_analyze::options`.
- Suppress: `# biome-ignore lint/<group>/<rule>: reason` before a line, `# biome-ignore-all lint/<group>/<rule>: reason` at the top of a file, and `# biome-ignore-start ...` / `# biome-ignore-end ...` around a range.
- Test: `cargo test -p biome_l4g_analyze`; the fixtures and the corpus test are in [CONTRIBUTING.md](CONTRIBUTING.md#test-files).
- The category of each rule (`lint/<group>/<rule>`) is in the patched `biome_diagnostics_categories` under `patches/`.

## Crates

| Crate | Role |
|---|---|
| `biome_l4g_syntax` | kinds, operators, name tables |
| `biome_l4g_factory` | generated AST builders |
| `biome_l4g_parser` | lexer and parser |
| `biome_l4g_formatter` | per-node format rules and layout |
| `biome_l4g_semantic` | semantic model: units, names, aliases, calls, SQL, taint |
| `biome_l4g_analyze` | lint rules, suppression comments |
| `dprint-plugin-4gl` | the wasm plugin: dprint's formatter and the Biome fork's language plugin |
| `tests_macros` | `gen_tests!`, the fixture test generator vendored from Biome |

## Biome integration contract

These crates are a Biome-shaped language library, used by the plugin. They follow the layout of `biome_graphql_*`. Released Biome does not use them: `biome_service` has no 4GL language, and its plugin loader loads only lint plugins. The [Biome fork](https://github.com/metalshark/biome) loads WebAssembly language plugins through its plugin host; this plugin speaks the fork's lint extension with the [Biome plugin SDK](https://github.com/metalshark/biome-plugin-sdk), so the fork formats and lints 4GL with the same `plugin.wasm` dprint runs. The crates are pinned to the Biome 0.7.3 crates.

What the crates give any host today:

- `biome_l4g_parser::parse_l4g(source)`, returning the tree and every diagnostic (no cap), and `parse_l4g_with_cache(source, cache)` for a host that keeps a `NodeCache`. There are no parser options.
- `biome_l4g_formatter::format_node(options, root)`, as Biome's `format_node` for its languages: it formats a whole tree and returns the `Formatted` result, whose `print()` gives the text; `format(options, root)` prints it. The options are `L4gFormatOptions` (it implements `biome_formatter::FormatOptions` and `Display`), in `pub mod context` with the option types; the crate re-exports `IndentStyle`, `IndentWidth`, `LineEnding`, `LineWidth` and `TrailingNewline` from `biome_formatter`, so a host needs no `biome_formatter` dependency to build them. The line ending and trailing newline are concrete: a host settles file-dependent choices first. `format_range` and `format_sub_tree` are not provided (the layout is planned over the whole file). There is no on-type formatting.
- `biome_l4g_semantic::semantic_model(root)`, the semantic model of a parsed script (see [Semantic model](#semantic-model)).
- `biome_l4g_analyze::analyze(root, filter, options, emit_signal)`, the lint rules (see [Lint rules](#lint-rules)).
- `L4gLanguage` in `biome_l4g_syntax`, a `biome_rowan::Language`.
- A file with parse errors: `format_node` formats whatever the tree holds, so the host decides, as Biome's service does with `formatWithErrors`.
- What the lint extension gives the fork: `get_lint_info` (language `l4g`, every rule with its group, default severity, recommended flag, fix kind and documentation link, and the memory factors for analysis and formatting), `lint` (syntax errors as category `parse` and rule diagnostics as `lint/<group>/<rule>`, with suppression actions on request), `fix_all`, `debug_tree` and `get_config_issues` for the `linter` key.
- Formatter options with no Biome counterpart: `max_blank_lines`, `keyword_case`, `function_case`, `identifier_case`, `class_case`, `align_declarations` and `split_declarations`.
