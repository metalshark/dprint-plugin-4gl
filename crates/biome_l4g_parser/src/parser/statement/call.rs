//! Calls and jumps: `Call`, `Gosub`, `Goto`, `Return`, `Onerrgo`, `Onintgo`. What follows on the line is checked by
//! `parse_statement`, so none of these rules looks for junk.

use super::database::parse_from_clause;
use crate::parser::expression::{
    ExpressionList, expect_label_reference, parse_arguments, parse_expression,
    parse_label_reference, parse_name_reference,
};
use crate::parser::parse_error::{expected_expression, expected_name};
use crate::parser::{L4gParser, NAME_SET, is_at_statement_end, is_nth_at_word};
use biome_l4g_syntax::L4gSyntaxKind::*;
use biome_l4g_syntax::T;
use biome_parser::parse_lists::ParseSeparatedList;
use biome_parser::prelude::ParsedSyntax::*;
use biome_parser::prelude::*;

/// `Call SUB(args) From SCRIPT`
pub(super) fn parse_call(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at(T![call]) {
        return Absent;
    }
    let m = p.start();
    p.bump(T![call]);
    parse_call_target(p);
    parse_arguments(p).ok();
    parse_call_with_clause(p).ok();
    parse_from_clause(p).ok();
    Present(m.complete(p, L4G_CALL_STATEMENT))
}

/// `SUB` or `=EXPRESSION`: the subprogram is named by a value.
fn parse_call_target(p: &mut L4gParser) {
    if p.at(T![=]) {
        let target = p.start();
        p.bump(T![=]);
        parse_expression(p).or_add_diagnostic(p, expected_expression);
        target.complete(p, L4G_DYNAMIC_CALL_TARGET);
    } else {
        parse_name_reference(p).or_add_diagnostic(p, expected_name);
    }
}

/// `With a, b`: the arguments of a call, written without parentheses. The list may be empty (`With From X`).
fn parse_call_with_clause(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at(T![with]) {
        return Absent;
    }
    let m = p.start();
    p.bump(T![with]);
    ExpressionList.parse_list(p);
    Present(m.complete(p, L4G_CALL_WITH_CLAUSE))
}

/// `LABEL`, `LABEL From SCRIPT`: where a jump goes.
fn parse_jump_target(p: &mut L4gParser) {
    expect_label_reference(p);
    parse_from_clause(p).ok();
}

/// `Gosub LABEL From SCRIPT`, `Goto LABEL`, `Goto LABEL From SCRIPT`
pub(super) fn parse_label_jump(p: &mut L4gParser) -> ParsedSyntax {
    let kind = match p.cur() {
        GOSUB_KW => L4G_GOSUB_STATEMENT,
        GOTO_KW => L4G_GOTO_STATEMENT,
        _ => return Absent,
    };
    let m = p.start();
    p.bump_any();
    parse_jump_target(p);
    Present(m.complete(p, kind))
}

pub(super) fn parse_return(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at(T![return]) {
        return Absent;
    }
    let m = p.start();
    p.bump(T![return]);
    if !is_at_statement_end(p) {
        parse_expression(p).ok();
    }
    Present(m.complete(p, L4G_RETURN_STATEMENT))
}

/// `Onerrgo LABEL From SCRIPT`, `Onintgo LABEL`, or a bare `Onerrgo` that resets the handler.
pub(super) fn parse_on_error(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at_ts(token_set![ONERRGO_KW, ONINTGO_KW]) {
        return Absent;
    }
    let m = p.start();
    p.bump_any();
    if !is_at_statement_end(p) && !p.at(T![from]) {
        parse_label_reference(p).ok();
    }
    parse_from_clause(p).ok();
    Present(m.complete(p, L4G_ON_ERROR_STATEMENT))
}

/// `true` at an event handler: `Onevent EVENT Call ...`, `Onevent EVENT Gosub ...`, and the key forms `Onkey 178 Titled
/// NAME Call ...` and `Onkey 178 Titled NAME Gosub ...`. A bare `Onevent` or `Onkey`, or any other shape, stays a
/// command.
pub(super) fn is_at_on_event(p: &mut L4gParser) -> bool {
    if !(is_nth_at_word(p, 0, "onevent") || is_nth_at_word(p, 0, "onkey"))
        || !(NAME_SET.contains(p.nth(1)) || p.nth(1) == L4G_NUMBER_LITERAL)
    {
        return false;
    }
    matches!(p.nth(2), CALL_KW | GOSUB_KW)
        || (p.nth(2) == TITLED_KW && p.nth(3) != EOL && matches!(p.nth(4), CALL_KW | GOSUB_KW))
}

/// `Onevent EVENT Call FUNC(args) From SCRIPT`, `Onevent EVENT Gosub LABEL From SCRIPT` and the key forms with a
/// `Titled NAME` after the key.
pub(super) fn parse_on_event(p: &mut L4gParser) -> ParsedSyntax {
    let m = p.start();
    parse_on_event_after(p, m)
}

/// `Global Onkey 179 Titled NAME Gosub LABEL`: the handler with the scope word that already opened `m`.
pub(super) fn parse_on_event_after(p: &mut L4gParser, m: Marker) -> ParsedSyntax {
    p.bump(T![ident]);
    parse_expression(p).or_add_diagnostic(p, expected_expression);
    if p.at(T![titled]) {
        let title = p.start();
        p.bump(T![titled]);
        parse_expression(p).or_add_diagnostic(p, expected_expression);
        title.complete(p, L4G_HANDLER_TITLE);
    }
    if p.at(T![call]) {
        p.bump(T![call]);
        parse_name_reference(p).or_add_diagnostic(p, expected_name);
        parse_arguments(p).ok();
        parse_from_clause(p).ok();
        Present(m.complete(p, L4G_ON_EVENT_CALL_STATEMENT))
    } else {
        p.expect(T![gosub]);
        parse_jump_target(p);
        Present(m.complete(p, L4G_ON_EVENT_GOSUB_STATEMENT))
    }
}
