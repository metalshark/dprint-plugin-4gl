//! This module defines the Concrete Syntax Tree used by Biome.
//!
//! The tree is entirely lossless, whitespace, comments, and errors are preserved.
//! It also provides traversal methods including parent, children, and siblings of nodes.
//!
//! This is a simple wrapper around the `rowan` crate which does most of the heavy lifting and is language agnostic.

use crate::{L4gRoot, L4gSyntaxKind};
use biome_rowan::Language;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize)]
pub struct L4gLanguage;

impl Language for L4gLanguage {
    type Kind = L4gSyntaxKind;
    type Root = L4gRoot;
}

pub type L4gSyntaxNode = biome_rowan::SyntaxNode<L4gLanguage>;
pub type L4gSyntaxNodeWithOffset = biome_rowan::SyntaxNodeWithOffset<L4gLanguage>;
pub type L4gSyntaxToken = biome_rowan::SyntaxToken<L4gLanguage>;
pub type L4gSyntaxElement = biome_rowan::SyntaxElement<L4gLanguage>;
pub type L4gSyntaxElementChildren = biome_rowan::SyntaxElementChildren<L4gLanguage>;
pub type L4gSyntaxList = biome_rowan::SyntaxList<L4gLanguage>;

/// The `&` that continues a statement across lines is trivia, and it has no piece kind of its own: it is a whitespace
/// piece whose text is `&`. This extension tells it apart. Anything that rewrites whitespace pieces (a formatter) must
/// keep these pieces.
pub trait L4gTriviaPieceExt {
    /// `true` if the piece is the `&` of a continued line.
    fn is_continuation(&self) -> bool;
}

impl L4gTriviaPieceExt for biome_rowan::SyntaxTriviaPiece<L4gLanguage> {
    fn is_continuation(&self) -> bool {
        self.is_whitespace() && is_continuation_text(self.text())
    }
}

/// `true` if `text` is the text of a continuation piece. This and `is_continuation` are the one definition of what a
/// continuation is.
pub fn is_continuation_text(text: &str) -> bool {
    text == "&"
}
