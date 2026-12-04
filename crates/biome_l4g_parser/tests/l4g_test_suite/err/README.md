# `err/` fixtures

`ok/` and `err/` have the same folders, one per construct group (`calls`, `commands`, `database`, `declarations`,
`entries`, `expressions`, `lexical`, `operators`, `statements`), and `tests/coverage.rs` checks it. Each fixture holds one case, and
each `err` fixture raises at least one diagnostic.

## No err twin per ok file

An `ok` file does not need an `err` file of the same name where the ok files only differ in a valid form of one
construct. These share the err fixture of the construct:

- The forms of one statement (`read_first`, `read_last`, `read_where`, ... share `err/database/read`-style fixtures
  and the clause fixtures `where`).
- The comparison, arithmetic, logical and literal forms (`comparison_*`, `binary_*`, `logical_*`, `date_literal_*`,
  `literal_*`) share `err/expressions/comparison`, `binary_*` and `logical_symbols`.
- The byte-level forms in `ok/lexical` (`crlf`, `lone_cr`, `tab_indent`, `trailing_blanks`, `no_final_newline`, `bom`,
  `continuation_crlf`) are valid by definition: there is no input at that level that is wrong, only `bom_junk` shows a
  BOM before a bad line.
- The case-insensitive keyword forms (`case_insensitive_*`) share `err/lexical/case_insensitive`.
- The string and comment forms (`string_*`, `comment_*`) share `err/lexical/unterminated_string`,
  `unterminated_single_string` and `comment`.
- The declaration variants (`local_*`, `const_sized`, `sized_dimensions`, `array_dimensions_*`, `value_*`) share the
  `local_*`, `array_dimensions` and `sized` fixtures.

## Inputs the parser accepts without a diagnostic

These inputs raise nothing, so they are not fixtures. Each is valid or unclear in Sage's documentation and the
real-script corpus, so the parser keeps accepting it. The pages are on developer.sage.com under
`/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/instructions/`.

| Input | Why it stays accepted |
| --- | --- |
| `Read` (no operand) | The Read page lists `CLASS`, `KEY`, `READ_MODE` and `KEYVAL_LIST` as all optional. The corpus has `Read Last` with no class. |
| `Delete` (no operand) | The Delete page lists a bare `Delete`: the mode is `Curr` and the table is the default one. |
| `B = [S]x` | `[S]x` is the class-prefixed system variable form (`[S]fstat`, rule L4G-16); nothing trails it. |
| `A = TAB()` | An empty argument list is a call with no arguments, which is valid; the parser cannot tell it from an array without its declaration. |
| `A = 1..` | An open range is valid in dimensions (`(1..)` after a declared name is in the corpus, and the Subprog page shows `2..`); the parser does not know the context at that point. |
| `A = 1 : : B = 2` | No page defines an empty statement between two `:`; the separator rule is not verified (NOT VERIFIED-1, rule L4G-05). The corpus has no case. |
| `Value A`, `Variable A`, `Const A` (no type) | The Subprog page lets an argument go without a declared type. `Local` and `Global` do report it. |

The inputs that were lenient before and now raise a diagnostic have fixtures: `Filter` and `Lock` with no operand
(`database/{filter_no_table,lock_empty}`), `Trbegin 5` (`database/trbegin_literal`), `Raz`, `Iomode` and `System` with no
operand (`commands/{raz_empty,iomode_empty,system_empty}`), `Local A`, `Local Mask`, `Local Mask , X`,
`Local Integer A,, B` and `Local Integer , A` (`declarations/{local_no_type,local_mask_empty,local_mask_leading_comma,
duplicate_comma,local_leading_comma}`), `Funprog F` with a bare `End` (`entries/funprog_end_value`), `Subprog A` with
`End 1` (`entries/subprog_end_value`; the Subprog page says no return value can be given) and `Next 5`
(`statements/next_target`).

## Nodes the parser never builds

`L4gBogus` has no fixture: it is the grammar's generic bogus kind, and the parser uses the specific kinds.
`tests/coverage.rs` lists it. Every other bogus kind has an `err` fixture, among them `L4gBogusMaskDeclarator`
(`declarations/mask_number`, `mask_close_paren`, `mask_junk_after_comma`, `mask_nul`: a token after `Mask` that cannot
start a declarator becomes a bogus declarator with one diagnostic).
