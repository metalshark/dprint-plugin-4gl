//! A crate for generated Syntax node definitions and utility macros.
//! Both the lexer and `biome_l4g_parser` rely on these definitions, therefore
//! they are wrapped in this crate to prevent cyclic dependencies

#![deny(clippy::use_self)]

#[macro_use]
mod generated;
pub mod syntax_ext;
mod syntax_node;
mod words;

pub use biome_rowan::{TextLen, TextRange, TextSize};
pub use generated::*;
pub use syntax_node::*;
pub use words::{is_builtin_function, is_command_verb};

use L4gSyntaxKind::*;
use biome_rowan::{AstNode, RawSyntaxKind, SyntaxKind, TriviaPieceKind};

impl From<u16> for L4gSyntaxKind {
    fn from(d: u16) -> Self {
        assert!(d <= (Self::__LAST as u16));
        // SAFETY: `L4gSyntaxKind` is a fieldless `#[repr(u16)]` enum whose discriminants run from 0 to `__LAST`
        // with no gaps (generated in kind order), and the assertion above rejects every value outside that range.
        unsafe { std::mem::transmute::<u16, Self>(d) }
    }
}

impl From<L4gSyntaxKind> for u16 {
    fn from(k: L4gSyntaxKind) -> Self {
        k as Self
    }
}

impl L4gSyntaxKind {
    /// Returns `true` for any keyword. Keywords are case-insensitive.
    #[inline]
    pub const fn is_keyword(self) -> bool {
        (self as u16) <= (Self::EXECSQL_KW as u16) && (self as u16) >= (Self::SUBPROG_KW as u16)
    }

    /// Returns `true` for a contextual keyword: a word that is a keyword in one statement or clause and a name
    /// everywhere else (`Titled`, `Prev`). The parser remaps it to `IDENT` where it is used as a name.
    #[inline]
    pub const fn is_contextual_keyword(self) -> bool {
        (self as u16) <= (Self::CURR_KW as u16) && (self as u16) > (Self::EXECSQL_KW as u16)
    }

    /// Returns `true` for a keyword or a contextual keyword: every kind the lexer makes from a word except `IDENT`.
    #[inline]
    pub const fn is_any_keyword(self) -> bool {
        self.is_keyword() || self.is_contextual_keyword()
    }
}

impl SyntaxKind for L4gSyntaxKind {
    const TOMBSTONE: Self = TOMBSTONE;
    const EOF: Self = EOF;

    fn is_bogus(&self) -> bool {
        matches!(
            self,
            L4G_BOGUS
                | L4G_BOGUS_STATEMENT
                | L4G_BOGUS_EXPRESSION
                | L4G_BOGUS_PARAMETER
                | L4G_BOGUS_DECLARATOR
                | L4G_BOGUS_FOR_COLUMN
                | L4G_BOGUS_NAME_PART
                | L4G_BOGUS_FILE_DECLARATOR
                | L4G_BOGUS_MASK_DECLARATOR
                | L4G_BOGUS_FILE_COLUMN
        )
    }

    /// The bogus kind that replaces a node of this kind when it is broken. A name binding is a parameter in
    /// `Subprog A(B)`, so the same kind has one answer; the list recovery in the parser names its own bogus kind.
    fn to_bogus(&self) -> Self {
        match self {
            kind if AnyL4gStatement::can_cast(*kind) => L4G_BOGUS_STATEMENT,
            kind if AnyL4gExpression::can_cast(*kind) => L4G_BOGUS_EXPRESSION,
            kind if AnyL4gDeclarator::can_cast(*kind) => L4G_BOGUS_DECLARATOR,
            kind if AnyL4gForColumn::can_cast(*kind) => L4G_BOGUS_FOR_COLUMN,
            kind if AnyL4gFileDeclarator::can_cast(*kind) => L4G_BOGUS_FILE_DECLARATOR,
            kind if AnyL4gMaskDeclarator::can_cast(*kind) => L4G_BOGUS_MASK_DECLARATOR,
            kind if AnyL4gFileColumn::can_cast(*kind) => L4G_BOGUS_FILE_COLUMN,
            kind if AnyL4gNamePart::can_cast(*kind) => L4G_BOGUS_NAME_PART,
            kind if AnyL4gParameter::can_cast(*kind) => L4G_BOGUS_PARAMETER,
            _ => L4G_BOGUS,
        }
    }

    #[inline]
    fn to_raw(&self) -> RawSyntaxKind {
        RawSyntaxKind(*self as u16)
    }

    #[inline]
    fn from_raw(raw: RawSyntaxKind) -> Self {
        Self::from(raw.0)
    }

    fn is_root(&self) -> bool {
        L4gRoot::can_cast(*self)
    }

    fn is_list(&self) -> bool {
        Self::is_list(*self)
    }

    /// Whitespace, comments, line ends that are continued with `&`, and the `&` itself are trivia.
    /// A line end that ends a statement is the token `EOL`, not trivia.
    fn is_trivia(self) -> bool {
        matches!(
            self,
            Self::NEWLINE | Self::WHITESPACE | Self::COMMENT | Self::CONTINUATION
        )
    }

    fn is_allowed_before_suppressions(&self) -> bool {
        *self == Self::UNICODE_BOM
    }

    fn to_string(&self) -> Option<&'static str> {
        Self::to_string(self)
    }
}

impl TryFrom<L4gSyntaxKind> for TriviaPieceKind {
    type Error = ();

    fn try_from(value: L4gSyntaxKind) -> Result<Self, Self::Error> {
        if value.is_trivia() {
            match value {
                L4gSyntaxKind::NEWLINE => Ok(Self::Newline),
                L4gSyntaxKind::WHITESPACE => Ok(Self::Whitespace),
                L4gSyntaxKind::COMMENT => Ok(Self::SingleLineComment),
                // The continuation marker has no piece kind of its own.
                L4gSyntaxKind::CONTINUATION => Ok(Self::Whitespace),
                _ => unreachable!("Not Trivia"),
            }
        } else {
            Err(())
        }
    }
}
