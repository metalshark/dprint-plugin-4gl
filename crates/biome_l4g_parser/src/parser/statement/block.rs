//! Program units and blocks: `Subprog`, `Funprog`, `Fmethod`, `Method`, `If`, `Case`, `For`, `While`, `Repeat`.

use super::declaration::parse_declarator;
use super::{OneLineBody, StatementList, complete_block, is_at_unit_start, parse_clause_list};
use crate::parser::expression::{
    LooseValueList, parse_expression, parse_expression_rest, parse_literal_name,
    parse_name_binding, parse_postfix,
};
use crate::parser::parse_error::{
    bare_default_clause, end_returns_no_value, expect_token, expected_declarator,
    expected_expression, expected_name, index_loop_needs_to, next_takes_variable,
    statements_before_when, two_default_clauses, unclosed_block, when_after_default,
    when_needs_value,
};
use crate::parser::recovery::{recover_by_stopping, recover_into};
use crate::parser::{
    Block, L4gParser, TYPE_SET, is_at_close_paren, is_at_comma_or_close_paren, is_at_statement_end,
    is_nth_at_statement_end,
};
use biome_l4g_syntax::L4gSyntaxKind::{self, *};
use biome_l4g_syntax::T;
use biome_parser::parse_lists::{ParseNodeList, ParseSeparatedList};
use biome_parser::prelude::ParsedSyntax::*;
use biome_parser::prelude::*;
use biome_rowan::TextRange;

/// The word and the range of the token that opened a block, for the diagnostic of a missing closer.
struct Opener {
    word: &'static str,
    range: TextRange,
}

impl Opener {
    /// Reads the opener at the cursor and bumps it.
    fn bump(p: &mut L4gParser, word: &'static str) -> Self {
        let range = p.cur_range();
        p.bump_any();
        Self { word, range }
    }

    /// Reports the missing closer.
    fn unclosed(&self, p: &mut L4gParser, closer: &str) {
        p.error(unclosed_block(p, self.word, closer, self.range));
    }
}

/// `Subprog NAME(A, B)` ... `End`, `Funprog NAME(A)` ... `End value`, `Fmethod NAME(A)` ... `End value`,
/// `Method NAME(A)` ... `End`
pub(super) fn parse_subprog(p: &mut L4gParser) -> ParsedSyntax {
    if !is_at_unit_start(p) {
        return Absent;
    }
    let m = p.start();
    let opener_kind = p.cur();
    let opener = Opener::bump(p, opener_text(opener_kind));

    parse_name_binding(p).or_add_diagnostic(p, expected_name);

    if p.at(T!['(']) {
        let parameters = p.start();
        p.bump(T!['(']);
        ParameterList.parse_list(p);
        expect_token(p, T![')']);
        parameters.complete(p, L4G_PARAMETERS);
    }

    let mut body = StatementList::subprogram();
    p.with_block(Block::Subprogram, |p| {
        body.parse_list(p);
    });

    let closed = p.at(T![end]);
    if closed {
        let end_range = p.cur_range();
        let has_value = !is_nth_at_statement_end(p, 1);
        // `End [value]`: the value is read only when the code was called by `func` or `fmet`, so a `Subprog` takes none.
        if has_value && opener_kind == SUBPROG_KW {
            p.error(end_returns_no_value(p, end_range));
        }
        parse_end_clause(p).ok();
    } else if !(opener_kind == SUBPROG_KW && body.ends_in_goto()) {
        // A `Subprog` whose body ends in a `Goto` needs no `End`: the next unit may start straight after it.
        opener.unclosed(p, "End");
    }

    // Anything left on the `End` line is junk after the subprogram, not part of it.
    Present(complete_block(p, m, L4G_SUBPROG_STATEMENT, closed))
}

fn opener_text(kind: L4gSyntaxKind) -> &'static str {
    match kind {
        FUNPROG_KW => "Funprog",
        FMETHOD_KW => "Fmethod",
        METHOD_KW => "Method",
        _ => "Subprog",
    }
}

/// `End [value]`. As a statement of its own, `parse_statement` checks what follows it.
pub(super) fn parse_end_clause(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at(END_KW) {
        return Absent;
    }
    let m = p.start();
    p.bump(END_KW);
    if !is_at_statement_end(p) {
        parse_expression(p).ok();
    }
    Present(m.complete(p, L4G_END_STATEMENT))
}

struct ParameterList;

impl ParseSeparatedList for ParameterList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_PARAMETER_LIST;

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        parse_name_binding(p)
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        is_at_close_paren(p)
    }

    recover_into!(
        L4G_BOGUS_PARAMETER,
        expected_name,
        is_at_comma_or_close_paren
    );

    fn separating_element_kind(&mut self) -> Self::Kind {
        T![,]
    }
}

/// How an `If` is written.
#[derive(Copy, Clone, PartialEq, Eq)]
enum IfForm {
    /// `If c`, the body on the lines below, an `Endif`.
    Block,
    /// `If c Then stmt`, or `If c Then a : b : Endif`.
    OneLine,
    /// `If c Then a : b Endif`: the body starts on the line of the `If` and an `Endif` closes that line. It is a block
    /// like the one written over several lines, so it holds the same label and transaction blocks.
    SameLine,
}

/// `If c` ... `Elsif c` ... `Else` ... `Endif`, `If c : stmt : Endif`, `If c Then stmt`
pub(super) fn parse_if(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at(T![if]) {
        return Absent;
    }
    let m = p.start();
    let opener = Opener::bump(p, "If");
    parse_expression(p).or_add_diagnostic(p, expected_expression);

    let form = if p.eat(T![then]) && !is_at_statement_end(p) {
        if p.has_endif_on_line() {
            IfForm::SameLine
        } else {
            IfForm::OneLine
        }
    } else {
        IfForm::Block
    };
    let needs_endif = p.with_block(Block::If, |p| parse_if_clauses(p, form));

    let closed = p.eat(T![endif]);
    if !closed && needs_endif {
        opener.unclosed(p, "Endif");
    }
    Present(complete_block(p, m, L4G_IF_STATEMENT, closed))
}

/// The body of an `If` and its `Elsif` and `Else` clauses. Returns `true` when an `Endif` is due: a one-line
/// `If c Then stmt` has none, unless it has an `Else` or an `Elsif`, or its body goes on after the line.
fn parse_if_clauses(p: &mut L4gParser, form: IfForm) -> bool {
    let closed_on_line = match form {
        IfForm::OneLine => parse_one_line_body(p),
        IfForm::Block => {
            StatementList::header_body("If").parse_list(p);
            false
        }
        IfForm::SameLine => {
            StatementList::block().parse_list(p);
            false
        }
    };
    let has_elsif = parse_elsif_clauses(p);
    let has_else = parse_else_clause(p);
    !closed_on_line || has_elsif || has_else
}

/// The body of a one-line `If c Then stmt`: one statement, or, when an `Endif` closes the same line
/// (`If c Then a : b : Endif`), every statement up to that `Endif`. Returns `false` when the body goes on
/// after the line (`If c Then a :` and `Endif` on the next line, or an `Else` on the next line), so an `Endif` is due.
fn parse_one_line_body(p: &mut L4gParser) -> bool {
    let mut list = OneLineBody::default();
    list.parse_list(p);
    list.closed_on_line()
}

/// The `Elsif` clauses. Returns `true` if there is one.
fn parse_elsif_clauses(p: &mut L4gParser) -> bool {
    let has_elsif = p.at(T![elsif]);
    ElsifClauseList.parse_list(p);
    has_elsif
}

struct ElsifClauseList;

impl ParseNodeList for ElsifClauseList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_ELSIF_CLAUSE_LIST;

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        if !p.at(T![elsif]) {
            return Absent;
        }
        let clause = p.start();
        p.bump(T![elsif]);
        parse_expression(p).or_add_diagnostic(p, expected_expression);
        p.eat(T![then]);
        StatementList::header_body("Elsif").parse_list(p);
        Present(clause.complete(p, L4G_ELSIF_CLAUSE))
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        !p.at(T![elsif])
    }

    recover_by_stopping!();
}

/// The `Else` clause. Returns `true` if there is one.
fn parse_else_clause(p: &mut L4gParser) -> bool {
    if !p.at(T![else]) {
        return false;
    }
    let clause = p.start();
    p.bump(T![else]);
    StatementList::else_body().parse_list(p);
    clause.complete(p, L4G_ELSE_CLAUSE);
    true
}

/// `Case x` ... `When a, b` ... `When Default` ... `Endcase`
pub(super) fn parse_case(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at(T![case]) {
        return Absent;
    }
    let m = p.start();
    let opener = Opener::bump(p, "Case");
    parse_expression(p).or_add_diagnostic(p, expected_expression);
    p.with_block(Block::Case, parse_case_body);

    let closed = p.eat(T![endcase]);
    if !closed {
        opener.unclosed(p, "Endcase");
    }
    Present(complete_block(p, m, L4G_CASE_STATEMENT, closed))
}

/// The statements before the first `When` (a diagnostic when there are any) and the `When` clauses.
fn parse_case_body(p: &mut L4gParser) {
    // Statements before the first `When` are not in any clause.
    let mut before_first_when = StatementList::header_body("Case");
    before_first_when.parse_list(p);
    if before_first_when.has_statements() {
        let range = p.cur_range();
        p.error(statements_before_when(p, range));
    }

    CaseClauseList::default().parse_list(p);
}

/// The `When` clauses of a `Case`, and a `When Default` once.
#[derive(Default)]
struct CaseClauseList {
    seen_default: bool,
}

impl ParseNodeList for CaseClauseList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_CASE_CLAUSE_LIST;

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        let range = p.cur_range();
        match p.cur() {
            T![when] if p.nth(1) == T![default] => {
                let clause = p.start();
                if self.seen_default {
                    p.error(two_default_clauses(p, range));
                }
                self.seen_default = true;
                p.bump(T![when]);
                p.bump(T![default]);
                StatementList::header_body("When Default").parse_list(p);
                Present(clause.complete(p, L4G_WHEN_DEFAULT_CLAUSE))
            }
            T![when] => {
                let clause = p.start();
                if self.seen_default {
                    p.error(when_after_default(p, range));
                }
                p.bump(T![when]);
                if is_at_statement_end(p) {
                    let here = p.cur_range();
                    p.error(when_needs_value(p, here));
                }
                LooseValueList::default().parse_list(p);
                StatementList::header_body("When").parse_list(p);
                Present(clause.complete(p, L4G_WHEN_CLAUSE))
            }
            T![default] => {
                // A bare `Default` is not the language: it is `When Default`.
                let clause = p.start();
                p.error(bare_default_clause(p, range));
                p.bump(T![default]);
                StatementList::header_body("Default").parse_list(p);
                Present(clause.complete(p, L4G_WHEN_DEFAULT_CLAUSE))
            }
            _ => Absent,
        }
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        !p.at_ts(token_set![T![when], T![default]])
    }

    recover_by_stopping!();
}

/// `For I = 1 To 10 Step 2` ... `Next I`, `For [ALIAS]KEY = x Where ...` ... `Next`
pub(super) fn parse_for(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at(T![for]) {
        return Absent;
    }
    let m = p.start();
    let opener = Opener::bump(p, "For");
    parse_for_header(p);
    p.with_block(Block::For, |p| {
        StatementList::header_body("For").parse_list(p);
    });

    let closed = p.at(T![next]);
    if closed {
        parse_next_clause(p);
    } else {
        opener.unclosed(p, "Next");
    }
    Present(complete_block(p, m, L4G_FOR_STATEMENT, closed))
}

/// `Next [variable]`
fn parse_next_clause(p: &mut L4gParser) {
    let next = p.start();
    p.bump(T![next]);
    if !is_at_statement_end(p) {
        let range = p.cur_range();
        if let Present(variable) = parse_expression(p)
            && matches!(
                variable.kind(p),
                L4G_NUMBER_LITERAL_EXPRESSION
                    | L4G_STRING_LITERAL_EXPRESSION
                    | L4G_DATE_LITERAL_EXPRESSION
            )
        {
            p.error(next_takes_variable(p, range));
        }
    }
    next.complete(p, L4G_NEXT_CLAUSE);
}

/// The header of a `For`: an index loop (`I = 1 To N Step S`), a list loop (`I = 1, 5, 9`), a key loop
/// (`[ALIAS]KEY = a To b Where ...`) or a loop over an SQL query (`(Char A) From "5" Sql "..." As [ALIAS]`).
fn parse_for_header(p: &mut L4gParser) {
    if p.at(T!['(']) && TYPE_SET.contains(p.nth(1)) {
        let header = p.start();
        parse_for_columns(p);
        parse_clause_list(p);
        header.complete(p, L4G_FOR_SQL_HEADER);
        return;
    }

    let header = p.start();
    let Present(mut first) = parse_postfix(p) else {
        if is_at_statement_end(p) {
            // `For` with nothing after it.
            let range = p.cur_range();
            p.error(expected_expression(p, range));
        }
        super::database::parse_read_mode(p).ok();
        parse_clause_list(p);
        header.complete(p, L4G_FOR_KEY_HEADER);
        return;
    };

    // `For [ALIAS] KEY Where ...`: a blank between the bracket and the key still names the key. A read mode
    // (`Prev`) or a keyword (`Where`) after the bracket is not a key.
    if first.kind(p) == L4G_CLASS_REFERENCE && p.at(IDENT) {
        let reference = first.precede(p);
        parse_literal_name(p).ok();
        first = reference.complete(p, L4G_FIELD_REFERENCE);
    }

    let is_key = matches!(first.kind(p), L4G_FIELD_REFERENCE | L4G_CLASS_REFERENCE)
        && !is_variable_reference(p, &first);
    if !is_key && p.at(T![=]) {
        p.bump(T![=]);
        let start = parse_expression(p);
        // A single string or date constant is a list of one value: `For V = 'A'` runs once, and has no `To` bound.
        let single_constant = !p.at(T![to])
            && matches!(
                &start,
                Present(value) if matches!(
                    value.kind(p),
                    L4G_STRING_LITERAL_EXPRESSION | L4G_DATE_LITERAL_EXPRESSION
                )
            );
        if p.at(T![,]) || single_constant {
            // A list loop: the first value is already parsed, so the list is built around it.
            let list = match start {
                Present(first_value) => first_value.precede(p),
                Absent => p.start(),
            };
            while p.eat(T![,]) {
                parse_expression(p).or_add_diagnostic(p, expected_expression);
            }
            list.complete(p, L4G_EXPRESSION_LIST);
            header.complete(p, L4G_FOR_LIST_HEADER);
            return;
        }
        start.or_add_diagnostic(p, expected_expression);
        if super::database::parse_to_clause(p).is_absent() {
            let range = p.cur_range();
            p.error(index_loop_needs_to(p, range));
        }
        super::database::parse_step_clause(p).ok();
        header.complete(p, L4G_FOR_INDEX_HEADER);
        return;
    }

    parse_expression_rest(p, first);
    super::database::parse_read_mode(p).ok();
    parse_clause_list(p);
    header.complete(p, L4G_FOR_KEY_HEADER);
}

/// `true` for a reference through a variable class, `[L]X`, `[M]X`, `[M:ALIAS]X`, `[V]X` or `[S]X`. Such a reference
/// is a variable, never a table key: `For [L]X = 1, 2, 3` is a loop over a list, not a read of a table.
fn is_variable_reference(p: &L4gParser, reference: &CompletedMarker) -> bool {
    let text = p.text(reference.range(p));
    let Some(class) = text
        .strip_prefix('[')
        .and_then(|rest| rest.split(']').next())
    else {
        return false;
    };
    let scope = class.split(':').next().unwrap_or(class);
    ["l", "m", "v", "s"]
        .iter()
        .any(|variable| scope.eq_ignore_ascii_case(variable))
}

/// `(Char NAME, Integer N)` in `For (Char NAME) From "5" Sql "select ..." As [ALIAS]`
fn parse_for_columns(p: &mut L4gParser) {
    let m = p.start();
    p.bump(T!['(']);
    ForColumnList.parse_list(p);
    expect_token(p, T![')']);
    m.complete(p, L4G_FOR_COLUMNS);
}

struct ForColumnList;

impl ParseSeparatedList for ForColumnList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_FOR_COLUMN_LIST;

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        if !p.at_ts(TYPE_SET) {
            return Absent;
        }
        let m = p.start();
        let ty = p.cur();
        let ty_marker = p.start();
        p.bump_any();
        ty_marker.complete(p, L4G_TYPE);
        parse_declarator(p, Some(ty)).or_add_diagnostic(p, expected_declarator);
        Present(m.complete(p, L4G_FOR_COLUMN))
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        is_at_close_paren(p)
    }

    recover_into!(
        L4G_BOGUS_FOR_COLUMN,
        expected_declarator,
        is_at_comma_or_close_paren
    );

    fn separating_element_kind(&mut self) -> Self::Kind {
        T![,]
    }
}

/// `While c` ... `Wend`
pub(super) fn parse_while(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at(T![while]) {
        return Absent;
    }
    let m = p.start();
    let opener = Opener::bump(p, "While");
    parse_expression(p).or_add_diagnostic(p, expected_expression);
    p.with_block(Block::While, |p| {
        StatementList::header_body("While").parse_list(p);
    });

    let closed = p.eat(T![wend]);
    if !closed {
        opener.unclosed(p, "Wend");
    }
    Present(complete_block(p, m, L4G_WHILE_STATEMENT, closed))
}

/// `Repeat` ... `Until c`
pub(super) fn parse_repeat(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at(T![repeat]) {
        return Absent;
    }
    let m = p.start();
    let opener = Opener::bump(p, "Repeat");
    p.with_block(Block::Repeat, |p| {
        StatementList::block().parse_list(p);
    });

    let closed = p.at(T![until]);
    if closed {
        let until = p.start();
        p.bump(T![until]);
        parse_expression(p).or_add_diagnostic(p, expected_expression);
        until.complete(p, L4G_UNTIL_CLAUSE);
    } else {
        opener.unclosed(p, "Until");
    }
    Present(complete_block(p, m, L4G_REPEAT_STATEMENT, closed))
}
