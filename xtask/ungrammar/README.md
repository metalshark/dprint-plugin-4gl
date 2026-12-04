# biome_ungrammar

Biome's fork of rust-analyzer's [Ungrammar](https://github.com/rust-analyzer/ungrammar).

This fork adds support for new syntax features, including:

- double-pipe (`||`) combinator for specifying "one or more of the alternatives, in any order"
- double-amp (`&&`) combinator for specifying "all of the alternatives, in any order"
- parsing documentation comments to attach to nodes and rules.

## Delta from the published crates

`biome_ungrammar` is not published on crates.io (checked 2026-12-03); Biome uses it from its repository. This folder is
a byte-identical copy of `crates/biome_ungrammar/src` at the release commit in `THIRD_PARTY_NOTICES.md`
(`476c04576d67594794ca8bd3e2c098bc607c4dd8`), apart from the manifest.

The published `ungrammar` crate (rust-analyzer, 1.16.1) is not a replacement. Biome's fork adds `Rule::UnorderedSome`
(`||`) and `Rule::UnorderedAll` (`&&`), digits inside identifiers, and `bail!` on a bare `&`, and drops `rust_grammar`.
Biome's `xtask/codegen` matches on both new `Rule` variants, so it does not compile against the published crate, and
trimming those arms would move the generator away from Biome's. The 4GL grammar uses neither combinator.
