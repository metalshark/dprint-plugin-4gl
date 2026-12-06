# `biome_l4g_semantic`

Biome's semantic model for Sage X3 4GL: units, bindings and references, file aliases and the tables behind them, labels and calls, the SQL of each `Execsql` and `For ... Sql` (assembled from its pieces and split into words), and the names that hold input or credentials. See [L4G.md](../../L4G.md#semantic-model) for what it reads and what it does not.

The entry point is `semantic_model(root)`.

## Tests

`src/tests.rs` builds the model of small scripts with neutral names. The test files and the ignored corpus test are listed in [CONTRIBUTING.md](../../CONTRIBUTING.md#test-files).
