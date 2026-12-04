//! Declarations: variables, masks and files.

use super::database::parse_from_clause;
use super::parse_clause_list;
use crate::parser::expression::{
    DimensionBoundList, ExpressionList, parse_class_prefix, parse_expression, parse_literal_name,
    parse_name_binding, parse_name_reference, parse_postfix, parse_qualified_name,
    skip_to_close_bracket,
};
use crate::parser::parse_error::{
    declaration_needs_type, expect_token, expected_declarator, expected_expression,
    missing_using_clause,
};
use crate::parser::recovery::{recover_by_stopping, recover_into};
use crate::parser::{
    L4gParser, TYPE_SET, TYPED_CLAUSE_SET, is_at_close_paren, is_at_comma_or_close_paren,
    is_at_comma_or_statement_end, is_at_name, is_at_statement_end, is_nth_at_word,
};
use biome_l4g_syntax::L4gSyntaxKind::{self, *};
use biome_l4g_syntax::T;
use biome_parser::diagnostic::expected_node;
use biome_parser::parse_lists::{ParseNodeList, ParseSeparatedList};
use biome_parser::prelude::ParsedSyntax::*;
use biome_parser::prelude::*;
use biome_rowan::TextRange;

/// The types whose first parenthesis group is a length, not a dimension.
fn takes_size(ty: L4gSyntaxKind) -> bool {
    matches!(
        ty,
        CHAR_KW | SCHAR_KW | CLBFILE_KW | BLBFILE_KW | LIBELLE_KW
    )
}

/// `Local Char A(20)(1..3), B`, `Value Integer N`, `Local Instance O Using C_X`
pub(super) fn parse_declaration(p: &mut L4gParser) -> ParsedSyntax {
    let m = p.start();
    let has_default = p.eat(T![default]);
    let scope = p.cur();
    let scope_range = p.cur_range();
    p.bump_any();

    // `Global Onkey 179 Titled NAME Gosub LABEL`: an event handler with a scope word.
    if !has_default && matches!(scope, LOCAL_KW | GLOBAL_KW) && super::call::is_at_on_event(p) {
        return super::call::parse_on_event_after(p, m);
    }

    if matches!(scope, LOCAL_KW | GLOBAL_KW) && is_at_control_head(p) {
        return parse_control_declaration(p, m);
    }

    let ty = if p.at_ts(TYPE_SET) {
        let ty = p.cur();
        let marker = p.start();
        p.bump_any();
        marker.complete(p, L4G_TYPE);
        Some(ty)
    } else {
        None
    };

    // The Local and Global pages list a type keyword in every form. `Value`, `Variable` and `Const` stay lenient:
    // the Subprog page lets an argument go without a declared type.
    if ty.is_none() && matches!(scope, LOCAL_KW | GLOBAL_KW) && is_at_name(p) {
        let name = p.text(scope_range).to_string();
        let range = p.cur_range();
        p.error(declaration_needs_type(p, &name, range));
    }

    DeclaratorList { ty }.parse_list(p);

    Present(m.complete(p, L4G_DECLARATION_STATEMENT))
}

pub(super) struct DeclaratorList {
    pub(super) ty: Option<L4gSyntaxKind>,
}

impl ParseSeparatedList for DeclaratorList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_DECLARATOR_LIST;

    fn allow_empty(&self) -> bool {
        false
    }

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        parse_declarator(p, self.ty)
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        is_at_statement_end(p)
    }

    fn diagnose_missing_element(&mut self, p: &mut Self::Parser<'_>) {
        let range = p.cur_range();
        p.error(expected_declarator(p, range));
    }

    recover_into!(
        L4G_BOGUS_DECLARATOR,
        expected_declarator,
        is_at_comma_or_statement_end
    );

    fn separating_element_kind(&mut self) -> Self::Kind {
        T![,]
    }
}

/// `NAME`, `NAME(20)`, `NAME(20)(1..3)`, `NAME() Sized 5`, `NAME Using CLASS`
pub(super) fn parse_declarator(p: &mut L4gParser, ty: Option<L4gSyntaxKind>) -> ParsedSyntax {
    if !is_at_name(p) {
        return Absent;
    }
    let m = p.start();
    parse_name_binding(p).ok();

    // The first group on a `Char` is its length; every other group is a dimension.
    if ty.is_some_and(takes_size) && p.at(T!['(']) {
        let size = p.start();
        p.bump(T!['(']);
        if !p.at(T![')']) {
            parse_expression(p).or_add_diagnostic(p, expected_expression);
        }
        expect_token(p, T![')']);
        size.complete(p, L4G_SIZE_CLAUSE);
    }

    DimensionList.parse_list(p);

    if p.at(T![sized]) {
        let sized = p.start();
        p.bump(T![sized]);
        parse_expression(p).or_add_diagnostic(p, expected_expression);
        sized.complete(p, L4G_SIZED_CLAUSE);
    }

    let has_using = p.at(T![using]);
    if has_using && p.nth(1) == T![=] {
        let using = p.start();
        p.bump(T![using]);
        p.bump(T![=]);
        parse_expression(p).or_add_diagnostic(p, expected_expression);
        using.complete(p, L4G_DYNAMIC_USING_CLAUSE);
    } else if has_using {
        super::database::parse_using_clause(p).ok();
    } else if ty == Some(INSTANCE_KW) {
        // Reported where the clause was due, so it comes after any fault in the name and its dimensions.
        let range = TextRange::empty(p.cur_range().start());
        p.error(missing_using_clause(p, range));
    }

    Present(m.complete(p, L4G_DECLARATOR))
}

/// The groups of bounds after the name of a declarator: `(1..3)(2)`.
struct DimensionList;

impl ParseNodeList for DimensionList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_DIMENSION_LIST;

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        if !p.at(T!['(']) {
            return Absent;
        }
        let dimension = p.start();
        p.bump(T!['(']);
        DimensionBoundList.parse_list(p);
        expect_token(p, T![')']);
        Present(dimension.complete(p, L4G_DIMENSION))
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        !p.at(T!['('])
    }

    recover_by_stopping!();
}

/// `Local Mask NAME [ALIAS]`, `Local Mask =[L]X [A]`, `Default Mask [M:X]`, `Mask FOLDER.NAME [A]`
pub(super) fn parse_mask_declaration(p: &mut L4gParser) -> ParsedSyntax {
    let m = p.start();
    // Only `Default Mask` takes a string expression for the mask: `Default Mask "[M:" + [M]X + "]"`.
    let default = p.at(T![default]);
    if !p.at(T![mask]) {
        p.bump_any();
    }
    p.bump(T![mask]);
    MaskDeclaratorList { default }.parse_list(p);
    Present(m.complete(p, L4G_MASK_DECLARATION_STATEMENT))
}

struct MaskDeclaratorList {
    default: bool,
}

impl ParseSeparatedList for MaskDeclaratorList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_MASK_DECLARATOR_LIST;

    fn allow_empty(&self) -> bool {
        false
    }

    fn diagnose_missing_element(&mut self, p: &mut Self::Parser<'_>) {
        let range = p.cur_range();
        p.error(expected_declarator(p, range));
    }

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        if p.at(T![,]) || is_at_statement_end(p) {
            return Absent;
        }
        // A declarator starts at `=`, `[` or a name. Any other token is not one: return `Absent` so that the
        // list recovers it into a bogus declarator (an empty `Present` element would stall the list).
        if !(p.at(T![=])
            || p.at(T!['['])
            || (self.default && p.at(L4G_STRING_LITERAL))
            || is_at_name(p))
        {
            return Absent;
        }
        let m = p.start();
        let dynamic = p.eat(T![=]);
        if dynamic || p.at(L4G_STRING_LITERAL) {
            parse_expression(p).or_add_diagnostic(p, expected_expression);
        } else if p.at(T!['[']) {
            // `[L]X` is a field, `[A]` alone is the alias.
            if bracket_is_followed_by_field(p) {
                parse_postfix(p).ok();
            }
        } else {
            parse_postfix(p).ok();
        }
        parse_alias_binding(p).ok();
        Present(m.complete(p, L4G_MASK_DECLARATOR))
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        is_at_statement_end(p)
    }

    recover_into!(
        L4G_BOGUS_MASK_DECLARATOR,
        expected_declarator,
        is_at_comma_or_statement_end
    );

    fn separating_element_kind(&mut self) -> Self::Kind {
        T![,]
    }
}

/// `true` if the bracket at the cursor is followed, with no blank between, by a word: `[L]X`.
fn bracket_is_followed_by_field(p: &mut L4gParser) -> bool {
    let mut n = 1;
    loop {
        match p.nth(n) {
            T![']'] => break,
            EOL | EOF => return false,
            _ => n += 1,
        }
    }
    let after = p.nth(n + 1);
    (after == IDENT || after.is_any_keyword()) && !p.has_nth_preceding_whitespace(n + 1)
}

/// `true` at `Titled [MASK] TITLE`, a statement of its own.
pub(super) fn is_at_titled_statement(p: &mut L4gParser) -> bool {
    p.at(T![titled]) && p.nth(1) == T!['[']
}

/// `Titled [MASK] TITLE`: the title of the window of a mask. It sits on its own line after the control that
/// declared the mask, so it is a statement, not a clause of that control.
pub(super) fn parse_titled_statement(p: &mut L4gParser) -> ParsedSyntax {
    let m = p.start();
    p.bump(T![titled]);
    parse_bracket_alias(p);
    parse_expression(p).or_add_diagnostic(p, expected_expression);
    Present(m.complete(p, L4G_TITLED_STATEMENT))
}

/// `[ALIAS]` or `[F:ALIAS]` where an alias is declared.
fn parse_alias_binding(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at(T!['[']) {
        return Absent;
    }
    let m = p.start();
    p.bump(T!['[']);
    parse_class_prefix(p);
    parse_name_binding(p).ok();
    skip_to_close_bracket(p);
    Present(m.complete(p, L4G_ALIAS_BINDING))
}

/// `Local File TABLE [ALIAS] Where ...`, `Local File A [X], B [Y]`, `Default File [ALIAS]`
pub(super) fn parse_file_declaration(p: &mut L4gParser) -> ParsedSyntax {
    if p.nth(2) == T!['('] {
        return parse_file_columns_declaration(p);
    }
    let m = p.start();
    p.bump_any();
    p.bump(T![file]);
    FileDeclaratorList.parse_list(p);
    parse_clause_list(p);
    Present(m.complete(p, L4G_FILE_DECLARATION_STATEMENT))
}

struct FileDeclaratorList;

impl ParseSeparatedList for FileDeclaratorList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_FILE_DECLARATOR_LIST;

    fn allow_empty(&self) -> bool {
        false
    }

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        let starts = p.at(T![=])
            || p.at(L4G_STRING_LITERAL)
            || p.at(T!['['])
            || p.at(IDENT)
            || p.cur().is_any_keyword();
        if !starts {
            return Absent;
        }
        let m = p.start();
        // `= EXPRESSION`: the file name is held in a variable. `Default File [ALIAS]` has no name.
        if p.at(T![=]) {
            let name = p.start();
            p.bump(T![=]);
            parse_expression(p).or_add_diagnostic(p, expected_expression);
            name.complete(p, L4G_DYNAMIC_FILE_NAME);
        } else if p.at(L4G_STRING_LITERAL) {
            parse_postfix(p).ok();
        } else if !p.at(T!['[']) && (p.at(IDENT) || p.cur().is_any_keyword()) {
            if p.nth(1) == T![.] {
                parse_qualified_name(p).ok();
            } else {
                parse_literal_name(p).ok();
            }
        }
        parse_alias_binding(p).ok();
        Present(m.complete(p, L4G_FILE_DECLARATOR))
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        is_at_statement_end(p) || p.at_ts(TYPED_CLAUSE_SET)
    }

    recover_into!(
        L4G_BOGUS_FILE_DECLARATOR,
        expected_declarator,
        |p: &mut L4gParser| is_at_comma_or_statement_end(p) || p.at_ts(TYPED_CLAUSE_SET)
    );

    fn separating_element_kind(&mut self) -> Self::Kind {
        T![,]
    }
}

/// The shape of the clause that a control word leads.
#[derive(Copy, Clone, PartialEq, Eq)]
enum ControlClause {
    /// `Folder Mask [M]`: the word, then `Mask`.
    Folder,
    /// `Listbox [ALIAS] FILE ...`: the word, then a bracket.
    Box,
    /// `At POS`, `Titled TITLE`: the word, then a value.
    Word,
}

/// A word of a form control. `head` words follow `Local` or `Global` and take a title and clauses, not a type;
/// `clause` is the clause the word leads inside a control. The words are names, not keywords.
struct ControlWord {
    word: &'static str,
    head: bool,
    clause: Option<ControlClause>,
}

const fn control_word(
    word: &'static str,
    head: bool,
    clause: Option<ControlClause>,
) -> ControlWord {
    ControlWord { word, head, clause }
}

const CONTROL_WORDS: [ControlWord; 10] = [
    control_word("inpbox", true, None),
    control_word("mesbox", true, None),
    control_word("selbox", true, None),
    control_word("listbox", true, Some(ControlClause::Box)),
    control_word("treebox", true, Some(ControlClause::Box)),
    control_word("pickbox", true, Some(ControlClause::Box)),
    control_word("leftbox", false, Some(ControlClause::Box)),
    control_word("folder", false, Some(ControlClause::Folder)),
    control_word("invfol", false, Some(ControlClause::Folder)),
    control_word("at", false, Some(ControlClause::Word)),
];

/// The table entry of the word at the cursor.
fn at_control_word(p: &mut L4gParser) -> Option<&'static ControlWord> {
    if !p.at(IDENT) {
        return None;
    }
    CONTROL_WORDS
        .iter()
        .find(|entry| is_nth_at_word(p, 0, entry.word))
}

/// `true` at the control word after `Local` or `Global`: `Inpbox`, `Mesbox`.
fn is_at_control_head(p: &mut L4gParser) -> bool {
    at_control_word(p).is_some_and(|entry| entry.head)
}

/// The clause that starts at the cursor, if one does.
fn control_clause(p: &mut L4gParser) -> Option<ControlClause> {
    if p.at(T![titled]) {
        return Some(ControlClause::Word);
    }
    match at_control_word(p)?.clause? {
        ControlClause::Folder if p.nth(1) == T![mask] => Some(ControlClause::Folder),
        ControlClause::Box if p.nth(1) == T!['['] => Some(ControlClause::Box),
        ControlClause::Word => Some(ControlClause::Word),
        _ => None,
    }
}

fn is_at_control_clause(p: &mut L4gParser) -> bool {
    p.at_ts(token_set![T![from], T![with], T![mask], T![as], T![,]]) || control_clause(p).is_some()
}

/// `Local Inpbox "TITLE" From FUNC At POS With PREV Mask [MASK] As [ALIAS]`
fn parse_control_declaration(p: &mut L4gParser, m: Marker) -> ParsedSyntax {
    parse_literal_name(p).ok();
    if !is_at_control_clause(p) && !is_at_statement_end(p) {
        parse_expression(p).or_add_diagnostic(p, expected_expression);
    }
    ControlClauseList.parse_list(p);
    Present(m.complete(p, L4G_CONTROL_DECLARATION_STATEMENT))
}

struct ControlClauseList;

impl ParseNodeList for ControlClauseList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_CONTROL_CLAUSE_LIST;

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        parse_control_clause(p)
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        !is_at_control_clause(p)
    }

    recover_by_stopping!();
}

fn parse_control_clause(p: &mut L4gParser) -> ParsedSyntax {
    match p.cur() {
        T![from] => parse_from_clause(p),
        T![with] => {
            let m = p.start();
            p.bump(T![with]);
            parse_expression(p).or_add_diagnostic(p, expected_expression);
            Present(m.complete(p, L4G_CONTROL_WITH_CLAUSE))
        }
        T![mask] => {
            let m = p.start();
            p.bump(T![mask]);
            parse_bracket_alias(p);
            Present(m.complete(p, L4G_CONTROL_MASK_CLAUSE))
        }
        T![as] => Present(parse_as_alias_clause(p)),
        T![,] => Present(parse_control_folder_clause(p)),
        _ => match control_clause(p) {
            Some(ControlClause::Folder) => Present(parse_control_folder_clause(p)),
            Some(ControlClause::Box) => Present(parse_control_box_clause(p)),
            _ => {
                let m = p.start();
                parse_literal_name(p).ok();
                parse_expression(p).or_add_diagnostic(p, expected_expression);
                Present(m.complete(p, L4G_CONTROL_WORD_CLAUSE))
            }
        },
    }
}

/// `Folder Mask [M]`, `, Invfol Mask [M]`
fn parse_control_folder_clause(p: &mut L4gParser) -> CompletedMarker {
    let m = p.start();
    p.eat(T![,]);
    if p.at(IDENT) && !is_at_statement_end(p) {
        parse_literal_name(p).ok();
    } else {
        let range = p.cur_range();
        p.error(expected_node("folder word", range, p));
    }
    if p.at(T![mask]) {
        let mask = p.start();
        p.bump(T![mask]);
        parse_bracket_alias(p);
        mask.complete(p, L4G_CONTROL_MASK_CLAUSE);
    } else {
        expect_token(p, T![mask]);
    }
    m.complete(p, L4G_CONTROL_FOLDER_CLAUSE)
}

/// `Listbox [ALIAS] FILE [L]COL = [F:ALIAS]FIELD Using "K:6X" Titled TITLE(1) , ...`
fn parse_control_box_clause(p: &mut L4gParser) -> CompletedMarker {
    let m = p.start();
    parse_literal_name(p).ok();
    parse_bracket_alias(p);
    // The table is a name. A parenthesis after it opens the first column, not a call: `Treebox [A] TBL (X-Y) Using ...`.
    if is_at_name(p) && p.nth(1) == T!['('] {
        parse_name_reference(p).or_add_diagnostic(p, expected_expression);
    } else {
        parse_expression(p).or_add_diagnostic(p, expected_expression);
    }
    ControlColumnList.parse_list(p);
    m.complete(p, L4G_CONTROL_BOX_CLAUSE)
}

/// The columns of a box: they end at the end of the statement, at the next clause of the control, and at the first
/// token that does not start a column.
struct ControlColumnList;

impl ParseNodeList for ControlColumnList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_CONTROL_COLUMN_LIST;

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        parse_control_column(p)
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        is_at_statement_end(p) || is_at_control_clause(p)
    }

    recover_by_stopping!();
}

/// `[F:ALIAS]FIELD Using "K:6X" Titled TITLE(1) ,`
fn parse_control_column(p: &mut L4gParser) -> ParsedSyntax {
    let m = p.start();
    if parse_expression(p).is_absent() {
        m.abandon(p);
        return Absent;
    }
    if p.at(T![using]) {
        let using = p.start();
        p.bump(T![using]);
        parse_expression(p).or_add_diagnostic(p, expected_expression);
        using.complete(p, L4G_CONTROL_COLUMN_USING);
    }
    if control_clause(p) == Some(ControlClause::Word) {
        parse_control_clause(p).ok();
    }
    p.eat(T![,]);
    Present(m.complete(p, L4G_CONTROL_COLUMN))
}

/// `[ALIAS]` that must be there.
fn parse_bracket_alias(p: &mut L4gParser) {
    parse_alias_binding(p)
        .or_add_diagnostic(p, |p, range| expected_node("alias in brackets", range, p));
}

/// `As [ALIAS]`
fn parse_as_alias_clause(p: &mut L4gParser) -> CompletedMarker {
    let m = p.start();
    p.bump(T![as]);
    parse_bracket_alias(p);
    m.complete(p, L4G_AS_ALIAS_CLAUSE)
}

/// `Local File (Char A(10), Date B) From Variable VA, VB As [ALIAS]`
fn parse_file_columns_declaration(p: &mut L4gParser) -> ParsedSyntax {
    let m = p.start();
    p.bump_any();
    p.bump(T![file]);
    p.bump(T!['(']);
    FileColumnList.parse_list(p);
    expect_token(p, T![')']);
    if p.at(T![from]) && p.nth(1) == T![variable] {
        let source = p.start();
        p.bump(T![from]);
        p.bump(T![variable]);
        ExpressionList.parse_list(p);
        source.complete(p, L4G_FILE_SOURCE_CLAUSE);
    } else if p.at(T![from]) && is_nth_at_word(p, 1, "system") {
        let source = p.start();
        p.bump(T![from]);
        parse_literal_name(p).ok();
        parse_expression(p).or_add_diagnostic(p, expected_expression);
        source.complete(p, L4G_FILE_SYSTEM_SOURCE_CLAUSE);
    }
    if p.at(T![as]) {
        parse_as_alias_clause(p);
    }
    Present(m.complete(p, L4G_FILE_COLUMNS_DECLARATION_STATEMENT))
}

struct FileColumnList;

impl ParseSeparatedList for FileColumnList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_FILE_COLUMN_LIST;

    fn allow_empty(&self) -> bool {
        false
    }

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        if !p.at_ts(TYPE_SET) {
            if !is_at_name(p) {
                return Absent;
            }
            let m = p.start();
            parse_name_binding(p).ok();
            return Present(m.complete(p, L4G_FILE_NAME_COLUMN));
        }
        let m = p.start();
        let ty = p.cur();
        let marker = p.start();
        p.bump_any();
        marker.complete(p, L4G_TYPE);
        parse_declarator(p, Some(ty)).or_add_diagnostic(p, expected_declarator);
        Present(m.complete(p, L4G_FILE_COLUMN))
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        is_at_close_paren(p)
    }

    fn diagnose_missing_element(&mut self, p: &mut Self::Parser<'_>) {
        let range = p.cur_range();
        p.error(expected_declarator(p, range));
    }

    recover_into!(
        L4G_BOGUS_FILE_COLUMN,
        expected_declarator,
        is_at_comma_or_close_paren
    );

    fn separating_element_kind(&mut self) -> Self::Kind {
        T![,]
    }
}
