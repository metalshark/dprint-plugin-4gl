//! Binary operator binding powers, read by the expression parser. The evidence for each fact is in `L4G.md`.

use biome_l4g_syntax::L4gSyntaxKind::{self, *};

/// The lowest binding power: operators that bind tighter than this one are parsed first.
pub(crate) const PREC_RANGE: u8 = 1;
pub(crate) const PREC_OR: u8 = 2;
pub(crate) const PREC_AND: u8 = 3;
pub(crate) const PREC_COMPARISON: u8 = 4;
/// `;` joins the parts of a key (`K = a;b;c`), so it binds tighter than a comparison.
pub(crate) const PREC_KEY: u8 = 5;
pub(crate) const PREC_ADDITIVE: u8 = 6;
pub(crate) const PREC_MULTIPLICATIVE: u8 = 7;
/// `^` is the power operator (`10^-6`); it binds tighter than `*`.
pub(crate) const PREC_POWER: u8 = 8;

/// The binding power of a binary operator token, higher binds tighter. Operators group from the left. `xor`, `?`, `or`
/// and `|` share one level, below `and` and `&`; a comparison binds tighter than both; `..` binds looser than
/// arithmetic and does not chain.
pub(crate) const fn binary_precedence(kind: L4gSyntaxKind) -> Option<u8> {
    Some(match kind {
        DOT2 => PREC_RANGE,
        OR_KW | XOR_KW | PIPE | QUESTION => PREC_OR,
        AND_KW | AMP => PREC_AND,
        EQ | NEQ | BANGEQ | L_ANGLE | R_ANGLE | LTEQ | GTEQ => PREC_COMPARISON,
        SEMICOLON => PREC_KEY,
        PLUS | MINUS => PREC_ADDITIVE,
        STAR | SLASH | PERCENT => PREC_MULTIPLICATIVE,
        CARET => PREC_POWER,
        _ => return None,
    })
}
