# `biome_l4g_analyze`

Biome's Sage X3 4GL linter: rules in seven groups, read from the syntax tree and the semantic model of `biome_l4g_semantic`, with Biome's suppression comments (`# biome-ignore lint/<group>/<rule>: reason`, `# biome-ignore-all ...`, and `# biome-ignore-start ...` / `# biome-ignore-end ...`). See [L4G.md](../../L4G.md#lint-rules) for how to run it.

The entry point is `analyze(root, filter, options, emit_signal)`. Set the file path so `is_generated` can [skip generated scripts](../../README.md#biome). A rule's options are the structs in `options`, put in the `AnalyzerOptions` under the rule's key; a rule without options takes none. `AnalysisFilter::default()` runs every rule; "recommended" marks the rules a host should turn on by default.

## SQL analysis

In [`Execsql`](https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/instructions/execsql.md) and [`For ... Sql`](https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/instructions/sql.md), a literal `From` selector chooses SQL Server (`5`, `S`, `s`) or Oracle (`3`, `O`, `o`). For dynamic or unknown selectors the analyser recognises both dialects. The optional nursery rules flag portability issues even when the selected database supports the syntax. These checks do not validate SQL grammar.

SQL rules read [assembled SQL tokens](../../L4G.md#semantic-model) from `Execsql` and `For ... Sql`. `noDirectX3Write`, `noLongSqlStatement`, `noQuotedInputInSql`, `noSqlConcatenation` and `noUnassembledSql` check only `Execsql`. A parenthesised `SELECT` has its own scope. Alias and schema checks accept bare, bracketed and double-quoted names with optional spaces around dots.

### SQL dialect references

| Syntax | SQL Server (Microsoft Learn) | Oracle Database 19c (SQL Language Reference) |
| --- | --- | --- |
| Row limits | [`TOP`](https://learn.microsoft.com/en-us/sql/t-sql/queries/top-transact-sql?view=sql-server-ver17), [`OFFSET` and `FETCH`](https://learn.microsoft.com/en-us/sql/t-sql/queries/select-order-by-clause-transact-sql?view=sql-server-ver17) | [`ROWNUM`](https://docs.oracle.com/en/database/oracle/oracle-database/19/sqlrf/ROWNUM-Pseudocolumn.html), [`SELECT` row limiting clause](https://docs.oracle.com/en/database/oracle/oracle-database/19/sqlrf/SELECT.html) |
| Strings and patterns | [Unicode constants](https://learn.microsoft.com/en-us/sql/t-sql/data-types/constants-transact-sql?view=sql-server-ver17), [`LIKE`](https://learn.microsoft.com/en-us/sql/t-sql/language-elements/like-transact-sql?view=sql-server-ver17) | [Alternative quoting](https://docs.oracle.com/en/database/oracle/oracle-database/19/sqlrf/Literals.html), [`LIKE`](https://docs.oracle.com/en/database/oracle/oracle-database/19/sqlrf/Pattern-matching-Conditions.html) |
| Write targets | [`UPDATE` with CTEs and aliases](https://learn.microsoft.com/en-us/sql/t-sql/queries/update-transact-sql?view=sql-server-ver17), [`MERGE`](https://learn.microsoft.com/en-us/sql/t-sql/statements/merge-transact-sql?view=sql-server-ver17) | [`UPDATE`](https://docs.oracle.com/en/database/oracle/oracle-database/19/sqlrf/UPDATE.html), [`MERGE`](https://docs.oracle.com/en/database/oracle/oracle-database/19/sqlrf/MERGE.html) |

## Rules

Options below show their defaults. Lists contain strings and replace the entire default list. Numeric thresholds are non-negative integers.

### complexity

#### `noLongSqlStatement`

Disallow a very long SQL statement. **Options** `maxLength` (1000 characters).

#### `noLongSubprogram`

Disallow a subprogram that is too long or too deeply nested. **Options** `maxStatements` (150), `maxDepth` (5).

### correctness

#### `noDeadCode`

Disallow statements after an unconditional `End` or `Return`. Recommended.

#### `noScalarIndexing`

Disallow indexing a parameter that is declared without a dimension. Recommended.

#### `noUnguardedDivision`

Disallow dividing by a variable that is never tested. Recommended.

#### `noUnreachableCleanup`

Disallow cleanup that can never run. Recommended.

#### `useFstatAfterWrite`

Require [`fstat`][fstat] to be tested after a write. Recommended.

#### `useFstatCheck`

Require [`fstat`][fstat] to be tested before the fields of a record that was just read are used. Recommended.

#### `useInputValidation`

Require a test of each input before the script uses it.

#### `useRollbackOnTrbegin`

Require [`Rollback`](https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/instructions/rollback.md) in a script that opens a transaction with [`Trbegin`](https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/instructions/trbegin.md). Recommended.

#### `useWhereOnUpdateDelete`

Require a `WHERE` on each `UPDATE` and `DELETE`. A filter inside a subquery or across a semicolon does not protect the outer write. Recommended.

### nursery

#### `noOracleOnlySyntax`

Report Oracle-specific syntax such as `ROWNUM`, `NVL`, `CONNECT BY` and alternative quoting.

#### `noSqlServerOnlySyntax`

Report SQL Server-only syntax.

### performance

#### `noCorrelatedSubquery`

Disallow a correlated subquery. Recommended.

#### `noFunctionOnColumn`

Disallow a function on a column in `WHERE`. A nested query’s select list is excluded. Oracle checks include [`TRUNC`](https://docs.oracle.com/en/database/oracle/oracle-database/19/sqlrf/TRUNC-date.html) and [`NVL`](https://docs.oracle.com/en/database/oracle/oracle-database/19/sqlrf/NVL.html). Numeric arguments and parameters such as `@p` and `:p` are ignored. Recommended.

#### `noLeadingLikeWildcard`

Disallow a leading `%` or `_` in a `LIKE` pattern, including `N'…'` and Oracle `q'[…]'` literals. Recommended.

#### `noNotInSubquery`

Disallow `NOT IN` with a subquery. Recommended.

#### `noOpenEndedRead`

Require an outer `WHERE` or [row limit](#usesqlrowlimit) on each `UNION` branch. Recommended.

#### `noOrAcrossColumns`

Disallow `OR` between conditions on different columns in the same query. Qualified names are compared part by part, so `[t].[A]` and `t.a` refer to the same column.

#### `noReadInLoop`

Disallow a keyed read inside a loop.

#### `noRepeatedRead`

Disallow reading the same record twice in one subprogram.

#### `noSqlSelectStar`

Disallow `SELECT *`. Recommended.

#### `noUnbracketedOr`

Disallow an `or` that is not grouped with parentheses. Recommended.

#### `noUnguardedTrace`

Disallow a trace call that runs on every pass. **Options** `traceCalls` (`["ECR_TRACE"]`).

#### `noUnkeyedLargeRead`

Disallow a `For` or `Filter` with no `Where` on a large table. Recommended. **Options** `largeTables` ([standard tables](src/options.rs#L148)).

#### `noUnkeyedOrderBy`

Disallow `Order By` on a read that has no key and no `Where`.

#### `useSqlRowLimit`

Require a row limit with outer `ORDER BY`. SQL Server `TOP` expressions and Oracle `ROWNUM` upper bounds apply per branch. An outer `FETCH FIRST` or `FETCH NEXT` limits the entire result. `OFFSET` alone skips rows.

### security

#### `noCrossDatabaseOrCatalog`

Disallow system catalogues and names in another database. Recommended.

#### `noDirectX3Write`

Check each `INSERT`, `UPDATE`, `DELETE` and `MERGE` in a batch, including after a CTE. SQL Server temporary tables and table variables are excluded. Audit advice applies to that statement alone. Recommended. **Options** `customPrefixes` (`["Y", "Z"]`).

#### `noDynamicEvalue`

Disallow `evalue` on text that is built at run time. Recommended.

#### `noDynamicTableName`

Disallow a table name that is built at run time. Recommended.

#### `noFilterFromInput`

Disallow a filter or `Where` condition that is built from input. Recommended.

#### `noHardCodedLocation`

Disallow host names, URLs, folders, e-mail addresses and paths written as string literals. Recommended. **Options** `folderNames` (`[]`).

#### `noHardCodedSchema`

Disallow a schema or folder name written in SQL text. Recommended. **Options** `folderNames` (`[]`).

#### `noQuotedInputInSql`

Disallow input joined inside a quoted SQL value. Recommended.

#### `noSecretInOutput`

Disallow a credential that reaches a trace, a file, a URL, a table or a caller. Recommended. **Options** `traceCalls` (`["ECR_TRACE"]`), `urlMarkers` (`["http://", "https://"]`).

#### `noSqlConcatenation`

Disallow input joined into SQL text. Recommended.

#### `noSqlExec`

Disallow `EXEC` and `sp_executesql` in SQL text. Recommended.

#### `noSystemCommand`

Disallow operating-system commands, and file opens on a path chosen by input. Recommended.

#### `useServiceAccessCheck`

Require a user, site or company check in a web-service entry that writes. **Options** `checkNames` (`["GUSER"]`).

### style

#### `noBackupFileName`

Disallow a backup or old copy kept as a script. Recommended.

#### `noCommentedCode`

Disallow commented-out code, including working-variable assignments such as `# WFOO = 1`. Recommended.

#### `noMagicMenuNumber`

Disallow a menu value typed as a number in a condition.

#### `noUnusedInput`

Disallow an input parameter that the script never reads.

#### `noUnusedLocals`

Disallow a local, or a label inside a program unit, that nothing uses. Recommended.

#### `useScriptNaming`

Require a custom script name and a header comment.

### suspicious

#### `noEqualsNull`

Disallow a comparison with `NULL` using `=`. Assignments in a `SET` list are exempt, including assignments following a subquery. Recommended.

#### `noMisspelledAssignment`

Disallow an assignment to an undeclared variable whose name is one or two letters off a declared one that nothing assigns. Recommended.

The search covers all eligible declarations with the same first three letters, even when more than 64 names qualify. It prefers shorter matching names, then the earliest declaration.

#### `noSwallowedError`

Disallow an error handler that swallows the error. Recommended.

#### `noUnassembledSql`

Disallow SQL text that the tokeniser could not assemble. Recommended.

#### `useOnerrgo`

Require an [`Onerrgo`](https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/instructions/onerrgo.md) handler in a script that writes. Recommended.

## Tests

`tests/specs/<group>/<rule>/` holds the fixtures of each rule and `tests/suppression/` the suppression tests. The test files and the ignored corpus test are listed in [CONTRIBUTING.md](../../CONTRIBUTING.md#test-files).

[fstat]: https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/variables/fstat.md
