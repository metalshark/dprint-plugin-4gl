# Sage X3 4GL (`l4g`) in this repository

Public language notes for the dprint plugin and the Biome-shaped crates here. This is not a Sage manual. Authoritative keyword status and instruction pages live on Sage's developer site; this file only records what **this** repository parses, formats and tests.

Names: **4GL** is the language family (Sage X3 script); **l4g** is this implementation's language id (the dprint key `l4g`, Biome's naming `L4g*`); **`biome_l4g_*`** are the Biome-shaped crates, named for the upstream path on purpose; **`dprint-plugin-4gl`** is the wasm host crate and the product; **`.src`** is the file extension.

## Official Sage references

- Keywords glossary (reserved words, status): https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/x3script-keywords-glossary.md
- Instructions index: https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/instructions/
- Concepts and engine notes: https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/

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
- Biome cannot load this module as a third-party plugin today; use dprint (see the root README warning).

## Crates

| Crate | Role |
|---|---|
| `biome_l4g_syntax` | kinds, operators, name tables |
| `biome_l4g_factory` | generated AST builders |
| `biome_l4g_parser` | lexer and parser |
| `biome_l4g_formatter` | per-node format rules and layout |
| `dprint-plugin-4gl` | dprint wasm plugin |
| `tests_macros` | `gen_tests!`, the fixture test generator vendored from Biome |

## Biome integration contract

These crates are a Biome-shaped language library, used by the dprint plugin. They follow the layout of `biome_graphql_*`, but Biome does not use them: `biome_service` has no 4GL language, and Biome's released plugin loader loads only lint plugins. Loading a third-party language in Biome is work on Biome itself, not on this repository. The crates are pinned to the Biome 0.7.3 crates.

What the crates give any host today:

- `biome_l4g_parser::parse_l4g(source)`, returning the tree and every diagnostic (no cap), and `parse_l4g_with_cache(source, cache)` for a host that keeps a `NodeCache`. There are no parser options.
- `biome_l4g_formatter::format_node(options, root)`, as Biome's `format_node` for its languages: it formats a whole tree and returns the `Formatted` result, whose `print()` gives the text; `format(options, root)` prints it. The options are `L4gFormatOptions` (it implements `biome_formatter::FormatOptions` and `Display`), in `pub mod context` with the option types; the crate re-exports `IndentStyle`, `IndentWidth`, `LineEnding`, `LineWidth` and `TrailingNewline` from `biome_formatter`, so a host needs no `biome_formatter` dependency to build them. The line ending and trailing newline are concrete: a host settles file-dependent choices first. `format_range` and `format_sub_tree` are not provided (the layout is planned over the whole file). There is no on-type formatting and no analyzer or semantic crate.
- `L4gLanguage` in `biome_l4g_syntax`, a `biome_rowan::Language`.
- A file with parse errors: `format_node` formats whatever the tree holds, so the host decides, as Biome's service does with `formatWithErrors`.
- Formatter options with no Biome counterpart: `max_blank_lines`, `keyword_case`, `function_case`, `identifier_case`, `class_case`, `align_declarations` and `split_declarations`.
