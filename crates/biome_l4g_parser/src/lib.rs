//! A lossless, error-tolerant parser for Sage X3 4GL (L4G, `.src` scripts), in the shape of Biome's language
//! parsers: [`parse_l4g`] gives the tree and every diagnostic.

#![deny(clippy::use_self)]

use biome_l4g_factory::L4gSyntaxFactory;
use biome_l4g_syntax::{L4gLanguage, L4gRoot, L4gSyntaxNode};
use biome_parser::event::process;
use biome_parser::tree_sink::LosslessTreeSink;
use biome_parser::{AnyParse, NodeParse};
use biome_rowan::{AstNode, NodeCache};
use parser::{L4gParser, parse_root};

pub use biome_parser::diagnostic::ParseDiagnostic;

mod lexer;
mod operators;
mod parser;
mod token_source;

pub(crate) type L4gLosslessTreeSink<'source> =
    LosslessTreeSink<'source, L4gLanguage, L4gSyntaxFactory>;

/// Parses the provided string as a Sage X3 4GL script. Every diagnostic is returned, in source order, however many
/// there are: the host decides how many to show.
pub fn parse_l4g(source: &str) -> L4gParse {
    let mut cache = NodeCache::default();
    parse_l4g_with_cache(source, &mut cache)
}

/// [`parse_l4g`] with a node cache the caller keeps, as `parse_graphql_with_cache` does: a host that parses the same
/// document again (an editor) reuses the nodes that did not change.
pub fn parse_l4g_with_cache(source: &str, cache: &mut NodeCache) -> L4gParse {
    let mut parser = L4gParser::new(source);

    parse_root(&mut parser);

    let (events, diagnostics, trivia) = parser.finish();

    let mut tree_sink = L4gLosslessTreeSink::with_cache(source, &trivia, cache);
    process(&mut tree_sink, events, diagnostics);
    let (green, diagnostics) = tree_sink.finish();

    L4gParse::new(green, diagnostics)
}

/// A utility struct for managing the result of a parser job
#[derive(Debug)]
pub struct L4gParse {
    root: L4gSyntaxNode,
    diagnostics: Vec<ParseDiagnostic>,
}

impl L4gParse {
    pub fn new(root: L4gSyntaxNode, diagnostics: Vec<ParseDiagnostic>) -> Self {
        Self { root, diagnostics }
    }

    /// The syntax node represented by this Parse result
    ///
    /// ```
    /// # use biome_l4g_parser::parse_l4g;
    /// # use biome_rowan::{AstNode, AstNodeList, SyntaxError};
    ///
    /// # fn main() -> Result<(), SyntaxError> {
    /// use biome_l4g_syntax::L4gSyntaxKind;
    /// let parse = parse_l4g("Local Integer I\n");
    ///
    /// let statements = parse.tree().statements();
    ///
    /// assert_eq!(statements.syntax().kind(), L4gSyntaxKind::L4G_STATEMENT_LIST);
    ///
    /// # Ok(())
    /// # }
    /// ```
    pub fn syntax(&self) -> L4gSyntaxNode {
        self.root.clone()
    }

    /// Get the diagnostics which occurred when parsing
    pub fn diagnostics(&self) -> &[ParseDiagnostic] {
        &self.diagnostics
    }

    /// Get the diagnostics which occurred when parsing
    pub fn into_diagnostics(self) -> Vec<ParseDiagnostic> {
        self.diagnostics
    }

    /// Returns [true] if the parser encountered some errors during the parsing.
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.is_error())
    }

    /// Convert this parse result into a typed AST node.
    ///
    /// # Panics
    /// Panics if the node represented by this parse result mismatches.
    pub fn tree(&self) -> L4gRoot {
        L4gRoot::unwrap_cast(self.syntax())
    }
}

impl From<L4gParse> for AnyParse {
    fn from(parse: L4gParse) -> Self {
        let root = parse.syntax();
        let diagnostics = parse.into_diagnostics();
        NodeParse::new(
            // A parsed root has no parent, so it can be sent.
            root.as_send().expect("a parsed root has no parent"),
            diagnostics,
        )
        .into()
    }
}
