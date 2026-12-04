//! Database statements, locks and the typed clauses (`Where`, `With`, `From`, `Sql`, `As`, `To`, `Step`,
//! `Using`, `Order By`, `Order With`) of the statements that have a typed shape.
//!
//! The parser accepts any typed clause on any verb. Which clauses a verb takes is not stated by the reference, so the
//! parser does not check it. The checks that remain are the ones the Sage pages state: `Commit`
//! and `Rollback` take no arguments, `Trbegin` needs its table list (the Trbegin page gives `TABLE_LIST` as required),
//! only the keyed verbs take a read mode, and `Filter`, `Link`, `Update` and `Execsql` need the parts their pages show.

use crate::parser::expression::{
    ExpressionList, is_at_comma_or_list_end, is_at_expression_list_end, parse_arguments,
    parse_class_reference, parse_expression, parse_expression_rest, parse_key_part_operand,
    parse_operand_above_comparison,
};
use crate::parser::parse_error::{
    execsql_needs_from_and_sql, expected_expression, filter_needs_table, link_needs_with_or_as,
    lock_needs_target, mode_not_taken, order_needs_by_or_with, transaction_takes_no_arguments,
    trbegin_needs_tables, trbegin_takes_tables, update_needs_with, where_takes_one_condition,
};
use crate::parser::recovery::{recover_by_stopping, recover_into};
use crate::parser::{
    CLAUSE_SET, DATABASE_VERB_SET, L4gParser, TYPED_CLAUSE_SET, is_nth_at_statement_end,
    is_nth_at_word,
};
use biome_l4g_syntax::L4gSyntaxKind::{self, *};
use biome_l4g_syntax::T;
use biome_parser::parse_lists::{ParseNodeList, ParseSeparatedList};
use biome_parser::parse_recovery::RecoveryResult;
use biome_parser::prelude::ParsedSyntax::*;
use biome_parser::prelude::*;
use biome_rowan::TextRange;

/// `true` for the verbs that read or move by key, which take a mode (`First`, `Last`, `Next`, `Prev`, `Curr`).
fn takes_mode(verb: L4gSyntaxKind) -> bool {
    matches!(
        verb,
        READ_KW | READLOCK_KW | LOOK_KW | REWRITE_KW | DELETE_KW
    )
}

/// `true` at a read mode: `First`, `Last`, `Next`, `Prev` or `Curr`.
pub(crate) fn is_at_read_mode(p: &L4gParser) -> bool {
    matches!(p.cur(), FIRST_KW | LAST_KW | NEXT_KW | PREV_KW | CURR_KW)
}

/// `First`, `Last`, `Next`, `Prev`, `Curr` after the key of a keyed statement.
pub(crate) fn parse_read_mode(p: &mut L4gParser) -> ParsedSyntax {
    if !is_at_read_mode(p) {
        return Absent;
    }
    let m = p.start();
    p.bump_any();
    Present(m.complete(p, L4G_READ_MODE))
}

/// `Read [F:ALIAS]KEY = a`, `Update [ALIAS] With A = 1 Where ...`, `Execsql From "F" Sql "..."`
///
/// Each check reports at the point the parser has reached, so the diagnostics stay in source order: the checks of the
/// verb and its arguments before the clauses are parsed, and the checks of a missing clause where the clauses ended.
pub(super) fn parse_database_statement(p: &mut L4gParser) -> ParsedSyntax {
    if !DATABASE_VERB_SET.contains(p.cur()) {
        return Absent;
    }
    let m = p.start();
    let verb = p.cur();
    let verb_range = p.cur_range();
    let name = p.text(verb_range).to_string();
    p.bump_any();

    // The Commit and Rollback pages give the instructions no argument. The first token is reported before the
    // arguments are parsed, so a fault inside them comes after it.
    let is_transaction_end = matches!(verb, COMMIT_KW | ROLLBACK_KW);
    let mut argument_reported = false;
    if is_transaction_end && !is_at_expression_list_end(p) {
        let range = p.cur_range();
        p.error(transaction_takes_no_arguments(p, &name, range));
        argument_reported = true;
    }

    let targets_start = p.cur_range().start();
    let bare_alias = verb != TRBEGIN_KW && is_at_alias_with_empty_key(p);
    if verb == TRBEGIN_KW {
        TableList.parse_list(p);
    } else if bare_alias {
        // `Read [ALIAS] =`: the alias alone; the `=` is the key, read from the current field values.
        let list = p.start();
        parse_class_reference(p).ok();
        list.complete(p, L4G_EXPRESSION_LIST);
    } else {
        DatabaseTargetList::default().parse_list(p);
    }
    let has_targets = p.cur_range().start() != targets_start;
    // The key written after the alias is the first clause; a read mode does not follow it.
    let key_ahead = bare_alias || (has_targets && p.at(IDENT) && p.nth(1) == T![=]);

    if !has_targets {
        match verb {
            TRBEGIN_KW => p.error(trbegin_needs_tables(p, &name, verb_range)),
            FILTER_KW => p.error(filter_needs_table(p, &name, verb_range)),
            _ => {}
        }
    }

    // `Next` closes a block, so it is a mode only on the verbs that take one.
    let mode_range = p.cur_range();
    let has_mode = !key_ahead
        && (takes_mode(verb) || matches!(p.cur(), FIRST_KW | LAST_KW))
        && parse_read_mode(p).is_present();

    if is_transaction_end {
        let argument = if has_mode {
            Some(mode_range)
        } else {
            p.at_ts(TYPED_CLAUSE_SET).then(|| p.cur_range())
        };
        if let Some(range) = argument
            && !argument_reported
        {
            p.error(transaction_takes_no_arguments(p, &name, range));
        }
    } else if has_mode && !takes_mode(verb) {
        p.error(mode_not_taken(p, &name, mode_range));
    }

    let mut clauses = ClauseList::new(key_ahead);
    clauses.parse_list(p);
    let has = |wanted: &[L4gSyntaxKind]| wanted.iter().any(|kind| clauses.kinds.contains(kind));
    let missing_at = TextRange::empty(p.cur_range().start());
    match verb {
        LINK_KW if !has(&[L4G_WITH_CLAUSE, L4G_AS_CLAUSE]) => {
            p.error(link_needs_with_or_as(p, &name, missing_at));
        }
        UPDATE_KW if !has(&[L4G_WITH_CLAUSE]) => {
            p.error(update_needs_with(p, &name, missing_at));
        }
        EXECSQL_KW if !has(&[L4G_FROM_CLAUSE]) || !has(&[L4G_SQL_CLAUSE]) => {
            p.error(execsql_needs_from_and_sql(p, &name, missing_at));
        }
        _ => {}
    }

    Present(m.complete(p, L4G_DATABASE_STATEMENT))
}

/// `Lock = NAME With lockwait = 5`, `Unlock = NAME`
pub(super) fn parse_lock(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at_ts(token_set![T![lock], T![unlock]]) {
        return Absent;
    }
    let m = p.start();
    let verb_range = p.cur_range();
    let is_lock = p.at(T![lock]);
    p.bump_any();
    if p.at(T![=]) {
        // `Lock = NAME`: no tables, an empty list.
        p.start().complete(p, L4G_EXPRESSION_LIST);
    } else {
        let list_start = p.cur_range().start();
        ExpressionList.parse_list(p);
        if is_lock && p.cur_range().start() == list_start {
            p.error(lock_needs_target(p, verb_range));
        }
    }
    if p.eat(T![=]) {
        parse_expression(p).or_add_diagnostic(p, expected_expression);
    }
    parse_clause_list(p);
    Present(m.complete(p, L4G_LOCK_STATEMENT))
}

/// The typed clauses of a statement, as a list.
pub(crate) fn parse_clause_list(p: &mut L4gParser) -> CompletedMarker {
    ClauseList::new(false).parse_list(p)
}

/// The typed clauses, led by the key of a read when `key_first` is set (`Read [ALIAS] KEY = a Where ...`). The list
/// remembers the kind of each clause, for the checks of the verb.
struct ClauseList {
    key_first: bool,
    kinds: Vec<L4gSyntaxKind>,
}

impl ClauseList {
    fn new(key_first: bool) -> Self {
        Self {
            key_first,
            kinds: Vec::new(),
        }
    }
}

impl ParseNodeList for ClauseList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_CLAUSE_LIST;

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        let clause = if std::mem::take(&mut self.key_first) && is_at_database_key(p) {
            parse_database_key(p)
        } else {
            parse_clause(p)
        };
        if let Present(clause) = &clause {
            self.kinds.push(clause.kind(p));
        }
        clause
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        !(p.at_ts(TYPED_CLAUSE_SET) || self.key_first && is_at_database_key(p))
    }

    recover_by_stopping!();
}

/// One typed clause.
fn parse_clause(p: &mut L4gParser) -> ParsedSyntax {
    match p.cur() {
        T![where] => {
            let m = p.start();
            p.bump(T![where]);
            parse_expression(p).or_add_diagnostic(p, expected_expression);
            if p.at(T![,]) {
                let range = p.cur_range();
                p.error(where_takes_one_condition(p, range));
                while p.at(T![,]) {
                    p.bump_any();
                    parse_expression(p).ok();
                }
            }
            Present(m.complete(p, L4G_WHERE_CLAUSE))
        }
        T![with] => {
            let m = p.start();
            p.bump(T![with]);
            WithOperandList.parse_list(p);
            Present(m.complete(p, L4G_WITH_CLAUSE))
        }
        T![from] => parse_from_clause(p),
        T![sql] => {
            let m = p.start();
            p.bump(T![sql]);
            parse_expression(p).or_add_diagnostic(p, expected_expression);
            Present(m.complete(p, L4G_SQL_CLAUSE))
        }
        T![as] => {
            let m = p.start();
            p.bump(T![as]);
            ExpressionList.parse_list(p);
            Present(m.complete(p, L4G_AS_CLAUSE))
        }
        T![to] => parse_to_clause(p),
        T![step] => parse_step_clause(p),
        T![using] => parse_using_clause(p),
        T![order] => Present(parse_order_clause(p)),
        _ => Absent,
    }
}

/// `From SCRIPT`, `From =EXPRESSION`
pub(crate) fn parse_from_clause(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at(T![from]) {
        return Absent;
    }
    let m = p.start();
    p.bump(T![from]);
    p.eat(T![=]);
    parse_expression(p).or_add_diagnostic(p, expected_expression);
    Present(m.complete(p, L4G_FROM_CLAUSE))
}

pub(crate) fn parse_to_clause(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at(T![to]) {
        return Absent;
    }
    let m = p.start();
    p.bump(T![to]);
    parse_expression(p).or_add_diagnostic(p, expected_expression);
    Present(m.complete(p, L4G_TO_CLAUSE))
}

pub(crate) fn parse_step_clause(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at(T![step]) {
        return Absent;
    }
    let m = p.start();
    p.bump(T![step]);
    parse_expression(p).or_add_diagnostic(p, expected_expression);
    Present(m.complete(p, L4G_STEP_CLAUSE))
}

pub(crate) fn parse_using_clause(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at(T![using]) {
        return Absent;
    }
    let m = p.start();
    p.bump(T![using]);
    ExpressionList.parse_list(p);
    Present(m.complete(p, L4G_USING_CLAUSE))
}

/// `Order By KEY [Asc|Desc]`, `Order With EXPRESSION`
fn parse_order_clause(p: &mut L4gParser) -> CompletedMarker {
    let m = p.start();
    p.bump(T![order]);
    if p.at(T![with]) {
        p.bump(T![with]);
        parse_expression(p).or_add_diagnostic(p, expected_expression);
        return m.complete(p, L4G_ORDER_WITH_CLAUSE);
    }
    if !p.eat(T![by]) {
        let range = p.cur_range();
        p.error(order_needs_by_or_with(p, range));
    } else if is_nth_at_word(p, 0, "key") && p.nth(1) == IDENT {
        return parse_order_by_key_clause(p, m);
    }
    if has_direction_before_semicolon(p) {
        OrderKeyPartList.parse_list(p);
        return m.complete(p, L4G_ORDER_BY_PARTS_CLAUSE);
    }
    ExpressionList.parse_list(p);
    p.eat_ts(token_set![T![asc], T![desc]]);
    m.complete(p, L4G_ORDER_BY_CLAUSE)
}

/// The tables of a `Trbegin`: names or classes, never a literal.
struct TableList;

impl ParseSeparatedList for TableList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_EXPRESSION_LIST;

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        let range = p.cur_range();
        let element = ExpressionList.parse_element(p);
        if let Present(completed) = &element
            && matches!(
                completed.kind(p),
                L4G_NUMBER_LITERAL_EXPRESSION
                    | L4G_STRING_LITERAL_EXPRESSION
                    | L4G_DATE_LITERAL_EXPRESSION
            )
        {
            p.error(trbegin_takes_tables(p, range));
        }
        element
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        is_at_expression_list_end(p)
    }

    recover_into!(
        L4G_BOGUS_EXPRESSION,
        expected_expression,
        is_at_comma_or_list_end
    );

    fn separating_element_kind(&mut self) -> Self::Kind {
        T![,]
    }
}

/// `COLUMN = value, COLUMN += value`: assignments, or plain expressions.
struct WithOperandList;

impl ParseSeparatedList for WithOperandList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_WITH_OPERAND_LIST;

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        let Present(target) = parse_operand_above_comparison(p) else {
            return Absent;
        };
        if p.at_ts(token_set![T![=], T![+=], T![-=], T![~=]]) {
            let m = target.precede(p);
            p.bump_any();
            parse_expression(p).or_add_diagnostic(p, expected_expression);
            return Present(m.complete(p, L4G_WITH_ASSIGNMENT));
        }
        Present(parse_expression_rest(p, target))
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        is_at_expression_list_end(p)
    }

    recover_into!(
        L4G_BOGUS_EXPRESSION,
        expected_expression,
        is_at_comma_or_list_end
    );

    fn separating_element_kind(&mut self) -> Self::Kind {
        T![,]
    }
}

/// `true` at `[ALIAS] =` or `[F:ALIAS] =` that is followed by the end of the targets: the alias alone, then an `=` with
/// no value. Reading by the current field values is written this way (`Read [ALIAS] =`).
fn is_at_alias_with_empty_key(p: &mut L4gParser) -> bool {
    if !p.at(T!['[']) {
        return false;
    }
    let mut n = 1;
    while matches!(p.nth(n), IDENT | T![:]) {
        n += 1;
    }
    if n == 1 || p.nth(n) != T![']'] || p.nth(n + 1) != T![=] {
        return false;
    }
    is_nth_at_statement_end(p, n + 2) || CLAUSE_SET.contains(p.nth(n + 2))
}

/// `true` at `KEY =` or `=`, the key of a read written after the alias.
fn is_at_database_key(p: &mut L4gParser) -> bool {
    p.at(T![=]) || (p.at(IDENT) && p.nth(1) == T![=])
}

/// `KEY = a;b`, `=`: the key of a read written after the alias. The name and the value are each optional.
fn parse_database_key(p: &mut L4gParser) -> ParsedSyntax {
    if !is_at_database_key(p) {
        return Absent;
    }
    let m = p.start();
    p.eat(IDENT);
    p.bump(T![=]);
    if !is_at_expression_list_end(p) {
        parse_expression(p).or_add_diagnostic(p, expected_expression);
    }
    Present(m.complete(p, L4G_DATABASE_KEY))
}

/// The targets of a database verb: expressions separated by commas. A list also ends before the key of a read written
/// after the alias (`Read [ALIAS] KEY = a`) and before a read mode, which follows the alias with no comma.
#[derive(Default)]
struct DatabaseTargetList {
    seen_element: bool,
}

impl ParseSeparatedList for DatabaseTargetList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_EXPRESSION_LIST;

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        let element = ExpressionList.parse_element(p);
        self.seen_element = element.is_present();
        element
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        is_at_expression_list_end(p)
            || (self.seen_element
                && p.last() != Some(COMMA)
                && ((p.at(IDENT) && p.nth(1) == T![=]) || is_at_read_mode(p)))
    }

    fn recover(
        &mut self,
        p: &mut Self::Parser<'_>,
        parsed_element: ParsedSyntax,
    ) -> RecoveryResult {
        ExpressionList.recover(p, parsed_element)
    }

    fn separating_element_kind(&mut self) -> Self::Kind {
        T![,]
    }
}

/// `Key NAME`, `Key NAME(2) Desc`, `Key NAME = a Asc; b Desc`: the rest of an `Order By Key` clause, from the word `Key`.
fn parse_order_by_key_clause(p: &mut L4gParser, m: Marker) -> CompletedMarker {
    p.bump(IDENT);
    p.bump(IDENT);
    parse_arguments(p).ok();
    if p.eat(T![=]) {
        if is_at_expression_list_end(p) {
            let range = p.cur_range();
            p.error(expected_expression(p, range));
        }
        OrderKeyPartList.parse_list(p);
    } else {
        p.start().complete(p, L4G_ORDER_KEY_PART_LIST);
        p.eat_ts(token_set![T![asc], T![desc]]);
    }
    m.complete(p, L4G_ORDER_BY_KEY_CLAUSE)
}

/// `a Asc; b Desc`: the parts of the key of an `Order By Key`, each with its own direction.
struct OrderKeyPartList;

impl ParseSeparatedList for OrderKeyPartList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_ORDER_KEY_PART_LIST;

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        let Present(value) = parse_key_part_operand(p) else {
            return Absent;
        };
        let m = value.precede(p);
        p.eat_ts(token_set![T![asc], T![desc]]);
        Present(m.complete(p, L4G_ORDER_KEY_PART))
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        is_at_expression_list_end(p)
    }

    recover_into!(
        L4G_BOGUS_EXPRESSION,
        expected_expression,
        |p: &mut L4gParser| { p.at(T![;]) || is_at_expression_list_end(p) }
    );

    fn separating_element_kind(&mut self) -> Self::Kind {
        T![;]
    }
}

/// `true` if an `Asc` or `Desc` is followed by `;` before the line ends: `Order By A Asc; B Desc`, where each part of the
/// key has its own direction.
fn has_direction_before_semicolon(p: &mut L4gParser) -> bool {
    let mut n = 0;
    while !is_nth_at_statement_end(p, n) && !matches!(p.nth(n), EOL | EOF) {
        if matches!(p.nth(n), ASC_KW | DESC_KW) && p.nth(n + 1) == T![;] {
            return true;
        }
        n += 1;
    }
    false
}
