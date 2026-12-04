# `biome_l4g_parser`

Biome's Sage X3 4GL parser: a line-oriented lexer, a lossless tree with error recovery into bogus nodes, and a fixture suite with snapshots. See [L4G.md](../../L4G.md#supported-syntax-overview) for the supported syntax and [Known limits](../../L4G.md#known-limits).

The entry point is `parse_l4g(source)`, which returns an `L4gParse` (the tree, every diagnostic in source order, and `has_errors`).

## Tests

The fixtures are `.src` files under `tests/l4g_test_suite/ok` (must parse cleanly) and `tests/l4g_test_suite/err` (must give a diagnostic), run by `tests/spec_tests.rs` and `tests/spec_test/mod.rs`. The test files, the helpers they share and the ignored corpus test are listed in [CONTRIBUTING.md](../../CONTRIBUTING.md#test-files).
