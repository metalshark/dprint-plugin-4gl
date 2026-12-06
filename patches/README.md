# Patched crates

Copies of crates.io crates that this workspace uses in place of the published ones, through `[patch.crates-io]` in the
root `Cargo.toml`. Each copy is the published package with a small, listed change; drop it when upstream has the change.

## `biome_diagnostics_categories` 0.7.3

A lint rule's category (`lint/<group>/<rule>`) must be an entry in this crate's static table, which `declare_lint_rule!`
and `rule_category!` look up at compile time. The copy adds the 50 categories of `biome_l4g_analyze` to
`src/categories.rs`, each in alphabetical order among the existing `lint/...` entries, with a link to the rule's heading in
`crates/biome_l4g_analyze/README.md` on GitHub (Biome's own site has no page for them). Nothing else differs: the
manifest, build script, `README.md`, `lib.rs` and features are those of the published package (the package ships no
licence file; its manifest declares `MIT OR Apache-2.0`, as this repository does). The files cargo adds to a package
(`.cargo_vcs_info.json`, `Cargo.toml.orig`, `Cargo.lock`) are left out.

To check the change, unpack the published crate and compare: `diff -r <unpacked> patches/biome_diagnostics_categories`
shows only added `lint/...` lines.
