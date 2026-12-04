//! A declaration that starts with its type and has no scope word: `Integer N`, `Char A(20), B`.

use super::declaration::DeclaratorList;
use crate::parser::{L4gParser, TYPE_SET, is_nth_at_statement_end};
use biome_l4g_syntax::L4gSyntaxKind::{self, *};
use biome_l4g_syntax::T;
use biome_parser::parse_lists::ParseSeparatedList;
use biome_parser::prelude::ParsedSyntax::*;
use biome_parser::prelude::*;

/// `true` at a type word that is followed by a declarator name and then the end of the statement, a size or
/// dimension group or a comma. Any other use of a type word at the start of a statement is not a declaration.
pub(super) fn is_at_typed_declaration(p: &mut L4gParser) -> bool {
    TYPE_SET.contains(p.cur())
        && p.cur() != FILE_KW
        && p.nth(1) == IDENT
        && (is_nth_at_statement_end(p, 2) || matches!(p.nth(2), T!['('] | T![,]))
}

/// `Integer N`, `Char A(20), B`
pub(super) fn parse_typed_declaration(p: &mut L4gParser) -> ParsedSyntax {
    let m = p.start();
    let ty: L4gSyntaxKind = p.cur();
    let marker = p.start();
    p.bump_any();
    marker.complete(p, L4G_TYPE);
    DeclaratorList { ty: Some(ty) }.parse_list(p);
    Present(m.complete(p, L4G_TYPED_DECLARATION_STATEMENT))
}
