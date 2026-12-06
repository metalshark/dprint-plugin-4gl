# `biome_l4g_syntax`

Biome's Sage X3 4GL syntax crate: SyntaxKind and common rowan definitions for biome_l4g_parser. The crate also holds the statement verb and built-in function table (`words.rs`; keywords and contextual keywords come from the generated kinds) and, in `syntax_ext`, the helpers the semantic model asks of the tree: units, calls, aliases and declared names. See [L4G.md](../../L4G.md) for the language and the fork.

## Trivia

Whitespace, comments, the line ends of blank or continued lines, and the `&` that continues a statement are trivia. The `&` has no trivia piece kind of its own: it is a whitespace piece whose text is `&`. `L4gTriviaPieceExt::is_continuation` tells it apart, and anything that rewrites whitespace pieces must keep it.
