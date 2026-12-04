//! The rule for the blank between two neighbouring tokens of a statement.
//!
//! Like Biome's token-pair rules (JS `in_parens`, the GraphQL separators) it decides one gap from the two tokens
//! either side of it: the node kinds of the tokens, not their text. A unary operator is always closed up against its
//! operand.

use biome_l4g_syntax::L4gSyntaxKind;
use biome_l4g_syntax::L4gSyntaxKind::*;

/// A unary `-`, `+` or `!` is closed up against its operand.
fn is_unary_operator(token: TokenContext) -> bool {
    token.parent == L4G_UNARY_EXPRESSION && matches!(token.kind, MINUS | PLUS | BANG)
}

/// A `(` that follows a callee or a name: a call, a parameter list, a dimension or a size clause.
fn is_call_paren(token: TokenContext) -> bool {
    token.kind == L_PAREN
        && matches!(
            token.parent,
            L4G_ARGUMENTS | L4G_PARAMETERS | L4G_DIMENSION | L4G_SIZE_CLAUSE
        )
}

fn is_class_colon(token: TokenContext) -> bool {
    token.kind == COLON && token.parent == L4G_CLASS_PREFIX
}

/// Nothing goes before a comma, a closing parenthesis, a dot or a range dots, nor before a call parenthesis.
fn closed_before(cur: TokenContext) -> bool {
    matches!(cur.kind, COMMA | R_PAREN | DOT | DOT2) || is_call_paren(cur)
}

/// Nothing goes after an opening parenthesis, a dot or range dots, or a unary operator.
fn closed_after(prev: TokenContext) -> bool {
    matches!(prev.kind, L_PAREN | DOT | DOT2) || is_unary_operator(prev)
}

/// `[F:ALIAS]`: nothing inside the brackets is spaced, and a field name or a size written against its closing
/// bracket stays against it (`[F:ALIAS]FIELD`, `[M:ALIAS]5`).
fn closed_by_brackets(prev: TokenContext, cur: TokenContext) -> bool {
    prev.kind == L_BRACK
        || cur.kind == R_BRACK
        || is_class_colon(prev)
        || is_class_colon(cur)
        || (prev.kind == R_BRACK && cur.kind == IDENT && cur.grand == L4G_FIELD_REFERENCE)
        || (prev.kind == R_BRACK && cur.kind == L4G_NUMBER_LITERAL && cur.adjacent)
}

/// Whether the rule writes a space between the two tokens.
pub(crate) fn has_gap(prev: TokenContext, cur: TokenContext) -> bool {
    !(closed_before(cur) || closed_after(prev) || closed_by_brackets(prev, cur))
}

#[derive(Clone, Copy)]
pub(crate) struct TokenContext {
    pub kind: L4gSyntaxKind,
    pub parent: L4gSyntaxKind,
    pub grand: L4gSyntaxKind,
    /// No blank or comment between this token and the one before it in the source.
    pub adjacent: bool,
}
