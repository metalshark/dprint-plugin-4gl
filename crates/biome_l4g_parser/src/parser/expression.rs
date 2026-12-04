//! Expressions: operators, calls, array indexes, `func` calls, `[F:ALIAS]FIELD` references and literals.

use super::parse_error::{expect_token, expected_expression, expected_label, expected_name};
use super::recovery::recover_into;
use super::statement::skip_to_statement_end;
use super::{CLAUSE_SET, L4gParser, is_at_name, is_at_statement_end, is_nth_at_word};
use crate::operators::{PREC_AND, PREC_COMPARISON, PREC_KEY, binary_precedence};
use biome_l4g_syntax::L4gSyntaxKind::{self, *};
use biome_l4g_syntax::T;
use biome_parser::parse_lists::ParseSeparatedList;
use biome_parser::prelude::ParsedSyntax::*;
use biome_parser::prelude::*;

pub(crate) fn parse_expression(p: &mut L4gParser) -> ParsedSyntax {
    parse_binary(p, 0)
}

/// Continues an expression whose first operand is already parsed.
pub(crate) fn parse_expression_rest(p: &mut L4gParser, left: CompletedMarker) -> CompletedMarker {
    parse_binary_rest(p, left, 0)
}

/// An expression whose operators all bind tighter than a comparison: the target of `COLUMN = value` in a `With` list.
pub(crate) fn parse_operand_above_comparison(p: &mut L4gParser) -> ParsedSyntax {
    parse_binary(p, PREC_COMPARISON)
}

/// One part of a key: an expression whose operators bind tighter than `;`, so the `;` after it is left to the caller.
pub(crate) fn parse_key_part_operand(p: &mut L4gParser) -> ParsedSyntax {
    parse_binary(p, PREC_KEY)
}

fn parse_binary(p: &mut L4gParser, min_precedence: u8) -> ParsedSyntax {
    let left = parse_unary(p);
    match left {
        Present(left) => Present(parse_binary_rest(p, left, min_precedence)),
        Absent => Absent,
    }
}

/// The most binary operators one chain holds. The tree of a chain is as deep as the chain is long, and the formatter
/// recurses over it, so the chain is bounded well below what a thread's stack drops: a release build overflows a 512 KB
/// stack at about 2,300 operators, and at about 350 when 199 blocks are open too. The longest chain in real scripts
/// has under 80 operators. A longer chain ends in one bogus expression and a diagnostic.
pub(crate) const MAX_OPERATOR_CHAIN: usize = 200;

fn parse_binary_rest(
    p: &mut L4gParser,
    mut left: CompletedMarker,
    min_precedence: u8,
) -> CompletedMarker {
    let mut operators = 0;
    while let Some(precedence) = binary_precedence(p.cur()) {
        if precedence <= min_precedence {
            break;
        }
        if p.at(T![;]) {
            left = parse_key_value_rest(p, left);
            continue;
        }
        if operators == MAX_OPERATOR_CHAIN {
            return parse_too_long_chain(p, left);
        }
        operators += 1;
        let m = left.precede(p);
        let operator = p.cur();
        p.bump_any();
        if operator == T![..] {
            // An open range, `1..`, has no end.
            if !is_at_expression_list_end(p) && p.cur() != T![,] {
                parse_binary(p, precedence).ok();
            }
            left = m.complete(p, L4G_RANGE_EXPRESSION);
            // A range does not chain: `1..2..3` leaves the second `..` to the statement's diagnostic.
            if p.at(T![..]) {
                break;
            }
        } else {
            parse_binary(p, precedence).or_add_diagnostic(p, expected_expression);
            left = m.complete(p, L4G_BINARY_EXPRESSION);
        }
    }
    left
}

/// The rest of the line after the last operator `MAX_OPERATOR_CHAIN` allows, with the chain so far, as one bogus
/// expression.
fn parse_too_long_chain(p: &mut L4gParser, left: CompletedMarker) -> CompletedMarker {
    let range = p.cur_range();
    p.error(
        p.err_builder(
            format!("An operator chain is longer than {MAX_OPERATOR_CHAIN} operators."),
            range,
        )
        .with_hint("Split the expression into several statements."),
    );
    let m = left.precede(p);
    skip_to_statement_end(p);
    m.complete(p, L4G_BOGUS_EXPRESSION)
}

/// `a;b;c`: the parts of a key. The last `;` may have no operand when a clause word follows (`Wrseq x; Using [F]`).
fn parse_key_value_rest(p: &mut L4gParser, first: CompletedMarker) -> CompletedMarker {
    let list = first.precede(p);
    while p.at(T![;]) {
        p.bump(T![;]);
        if is_at_expression_list_end(p) || p.at(T![,]) {
            break;
        }
        parse_binary(p, PREC_KEY).or_add_diagnostic(p, expected_expression);
    }
    let list = list.complete(p, L4G_KEY_VALUE_LIST);
    list.precede(p).complete(p, L4G_KEY_VALUE_EXPRESSION)
}

/// A prefix operator (`- + !`) with its operand, `Not` with its operand at `And` precedence, or a postfix expression.
/// Each operator is a node of the tree, so each counts one level of nesting: a run past the limit ends in one bogus
/// expression, and the tree never gets deeper than a thread's stack can drop.
fn parse_unary(p: &mut L4gParser) -> ParsedSyntax {
    if p.at_ts(token_set![T![-], T![+], T![!]]) {
        return nested(p, |p| {
            let m = p.start();
            p.bump_any();
            parse_unary(p).or_add_diagnostic(p, expected_expression);
            Present(m.complete(p, L4G_UNARY_EXPRESSION))
        });
    }
    if p.at(T![not]) {
        parse_not(p)
    } else {
        parse_postfix(p)
    }
}

fn parse_not(p: &mut L4gParser) -> ParsedSyntax {
    nested(p, |p| {
        let m = p.start();
        p.bump_any();
        parse_binary(p, PREC_AND).or_add_diagnostic(p, expected_expression);
        Present(m.complete(p, L4G_UNARY_EXPRESSION))
    })
}

/// Runs `parse` one level deeper. Past the nesting limit the rest of the line is one bogus expression.
fn nested(p: &mut L4gParser, parse: impl FnOnce(&mut L4gParser) -> ParsedSyntax) -> ParsedSyntax {
    p.with_nesting(parse)
        .unwrap_or_else(|| Present(parse_too_deep_expression(p)))
}

/// The rest of the line past the nesting limit, as one bogus expression.
fn parse_too_deep_expression(p: &mut L4gParser) -> CompletedMarker {
    let m = p.start();
    p.bump_any();
    skip_to_statement_end(p);
    m.complete(p, L4G_BOGUS_EXPRESSION)
}

/// `true` for any word: a name or a keyword. After a `.` or an adjacent `]` a keyword is a plain name.
fn is_at_any_word(p: &L4gParser) -> bool {
    p.at(IDENT) || p.cur().is_any_keyword()
}

fn is_nth_at_any_word(p: &mut L4gParser, n: usize) -> bool {
    let kind = p.nth(n);
    kind == IDENT || kind.is_any_keyword()
}

/// A primary expression followed by any number of `.NAME` members and `(args)` calls. Whether `NAME(x)` calls a
/// function or indexes an array is not known here; the callee tells.
pub(crate) fn parse_postfix(p: &mut L4gParser) -> ParsedSyntax {
    let Present(mut expression) = parse_primary(p) else {
        return Absent;
    };

    loop {
        let kind = expression.kind(p);
        let is_reference = matches!(
            kind,
            L4G_NAME_REFERENCE | L4G_FIELD_REFERENCE | L4G_MEMBER_EXPRESSION | L4G_CALL_EXPRESSION
        ) || kind == L4G_FUNC_EXPRESSION;
        if p.at(T![.]) && is_reference && is_nth_at_any_word(p, 1) {
            // GACTX.USER, ARR(1).PROP, fmet OBJ.ARR(1).METHOD()
            let m = expression.precede(p);
            p.bump(T![.]);
            parse_literal_name(p).ok();
            expression = m.complete(p, L4G_MEMBER_EXPRESSION);
        } else if p.at(T!['('])
            && (kind != L4G_CALL_EXPRESSION && kind != L4G_FUNC_EXPRESSION && is_reference
                || kind == L4G_CLASS_REFERENCE)
        {
            // NAME(x), OBJ.PROP(2), [L]X(2, 3). A call is not called again: `F(1)(2)` is written only in declarations
            // (`Char X(250)(1..16)`); no Sage page and no script uses it in an expression.
            let m = expression.precede(p);
            parse_arguments(p).ok();
            expression = m.complete(p, L4G_CALL_EXPRESSION);
        } else {
            break;
        }
    }

    Present(expression)
}

fn parse_primary(p: &mut L4gParser) -> ParsedSyntax {
    match p.cur() {
        L4G_NUMBER_LITERAL => {
            let m = p.start();
            p.bump_any();
            Present(m.complete(p, L4G_NUMBER_LITERAL_EXPRESSION))
        }
        L4G_STRING_LITERAL => {
            let m = p.start();
            p.bump_any();
            Present(m.complete(p, L4G_STRING_LITERAL_EXPRESSION))
        }
        L4G_DATE_LITERAL => {
            let m = p.start();
            p.bump_any();
            Present(m.complete(p, L4G_DATE_LITERAL_EXPRESSION))
        }
        L4G_LABEL_LITERAL => parse_label_reference(p),
        T!['['] => parse_bracket_reference(p),
        T![func] | T![fmet] => parse_func_expression(p),
        T!['('] => nested(p, |p| {
            let m = p.start();
            p.bump(T!['(']);
            parse_expression(p).or_add_diagnostic(p, expected_expression);
            expect_token(p, T![')']);
            Present(m.complete(p, L4G_PARENTHESIZED_EXPRESSION))
        }),
        // `mod(n, i)` is a call: the word is a function name here.
        T![mod] if p.nth(1) == T!['('] => parse_name_reference(p),
        NEWINSTANCE_KW if is_at_new_instance(p) => parse_new_instance(p),
        FUNCIU_KW if is_at_java_bridge_call(p) => parse_java_bridge_call(p),
        _ if is_at_name(p) => parse_name_reference(p),
        _ => Absent,
    }
}

/// `NewInstance` starts an allocation when a class name or `=` follows.
fn is_at_new_instance(p: &mut L4gParser) -> bool {
    p.nth(1) == IDENT || p.nth(1) == T![=]
}

/// `NewInstance CLASS`, `NewInstance CLASS(args) AllocGroup GROUP`, and the deprecated `NewInstance =GROUP , CLASS`.
fn parse_new_instance(p: &mut L4gParser) -> ParsedSyntax {
    let m = p.start();
    p.bump(T![newinstance]);
    if p.at(T![=]) {
        // The deprecated form names the allocation group first: `NewInstance =GROUP , CLASS`.
        let legacy = p.start();
        p.bump(T![=]);
        parse_primary(p).or_add_diagnostic(p, expected_expression);
        expect_token(p, T![,]);
        legacy.complete(p, L4G_LEGACY_ALLOC_GROUP);
    }
    parse_name_reference(p).or_add_diagnostic(p, expected_expression);
    parse_arguments(p).ok();
    if p.at(T![allocgroup]) {
        let clause = p.start();
        p.bump(T![allocgroup]);
        parse_postfix(p).or_add_diagnostic(p, expected_expression);
        clause.complete(p, L4G_ALLOC_GROUP_CLAUSE);
    }
    Present(m.complete(p, L4G_NEW_INSTANCE_EXPRESSION))
}

/// `Funciu` starts a call through the Java bridge when `=` follows.
fn is_at_java_bridge_call(p: &mut L4gParser) -> bool {
    p.nth(1) == T![=]
}

/// `Funciu = "CLASS:METHOD" Using [ALIAS] With (args)`
fn parse_java_bridge_call(p: &mut L4gParser) -> ParsedSyntax {
    nested(p, |p| {
        let m = p.start();
        p.bump(T![funciu]);
        p.bump(T![=]);
        parse_expression(p).or_add_diagnostic(p, expected_expression);
        if p.at(T![using]) {
            let using = p.start();
            p.bump(T![using]);
            ExpressionList.parse_list(p);
            using.complete(p, L4G_USING_CLAUSE);
        }
        p.eat(T![with]);
        parse_arguments(p).ok();
        Present(m.complete(p, L4G_JAVA_BRIDGE_CALL_EXPRESSION))
    })
}

/// A name that uses a binding: a variable, an array, a function, a subprogram.
pub(crate) fn parse_name_reference(p: &mut L4gParser) -> ParsedSyntax {
    parse_name_node(p, L4G_NAME_REFERENCE)
}

/// A name that introduces a variable, parameter, declarator, column or subprogram.
pub(crate) fn parse_name_binding(p: &mut L4gParser) -> ParsedSyntax {
    parse_name_node(p, L4G_NAME_BINDING)
}

fn parse_name_node(p: &mut L4gParser, kind: L4gSyntaxKind) -> ParsedSyntax {
    if !is_at_name(p) && !(p.at(T![mod]) && kind == L4G_NAME_REFERENCE) {
        return Absent;
    }
    let m = p.start();
    p.bump_remap(T![ident]);
    Present(m.complete(p, kind))
}

/// A name looked up in a dictionary or on an object: a member, a field, a part of a qualified name. Any word is
/// accepted, so a keyword never needs escaping there.
pub(crate) fn parse_literal_name(p: &mut L4gParser) -> ParsedSyntax {
    if !is_at_any_word(p) {
        return Absent;
    }
    let m = p.start();
    p.bump_remap(T![ident]);
    Present(m.complete(p, L4G_LITERAL_NAME))
}

/// `$LABEL` or a bare name, in an expression.
pub(crate) fn parse_label_reference(p: &mut L4gParser) -> ParsedSyntax {
    parse_label_node(p, L4G_LABEL_REFERENCE)
}

/// `$LABEL` or a bare name where a label is defined.
pub(crate) fn parse_label_binding(p: &mut L4gParser) -> ParsedSyntax {
    parse_label_node(p, L4G_LABEL_BINDING)
}

fn parse_label_node(p: &mut L4gParser, kind: L4gSyntaxKind) -> ParsedSyntax {
    match p.cur() {
        L4G_LABEL_LITERAL => {
            let m = p.start();
            p.bump_any();
            Present(m.complete(p, kind))
        }
        _ if is_at_name(p) => {
            let m = p.start();
            p.bump_remap(T![ident]);
            Present(m.complete(p, kind))
        }
        _ => Absent,
    }
}

pub(crate) fn expect_label_reference(p: &mut L4gParser) {
    parse_label_reference(p).or_add_diagnostic(p, expected_label);
}

/// `[F:ALIAS]`, `[ALIAS]`: the class and alias of a table or a mask. Returns the node; the tokens inside are `[`,
/// words and `:` as the lexer made them. Anything else inside the brackets is skipped, and the node turns bogus.
pub(crate) fn parse_class_reference(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at(T!['[']) {
        return Absent;
    }
    let m = p.start();
    p.bump(T!['[']);
    parse_class_prefix(p);
    if p.at(IDENT) {
        let alias = p.start();
        p.bump(IDENT);
        alias.complete(p, L4G_ALIAS_REFERENCE);
    }
    skip_to_close_bracket(p);
    Present(m.complete(p, L4G_CLASS_REFERENCE))
}

/// The `F:` of `[F:ALIAS]`.
pub(crate) fn parse_class_prefix(p: &mut L4gParser) {
    if p.at(IDENT) && p.nth(1) == T![:] {
        let prefix = p.start();
        p.bump(IDENT);
        p.bump(T![:]);
        prefix.complete(p, L4G_CLASS_PREFIX);
    }
}

/// Closes a bracket. Tokens that are not part of a reference are kept inside the node, with one diagnostic.
pub(crate) fn skip_to_close_bracket(p: &mut L4gParser) {
    if expect_token(p, T![']']) {
        return;
    }
    while !p.at(EOF) && !is_at_statement_end(p) && !p.at(T![']']) {
        p.bump_any();
    }
    p.eat(T![']']);
}

/// `[F:ALIAS]FIELD`: the bracket, then a field name that follows it with no blank between. A word that is separated
/// from the bracket (`Read [ABC] First`) is not a field.
fn parse_bracket_reference(p: &mut L4gParser) -> ParsedSyntax {
    let has_field_prefix = is_at_field_class(p);
    let Present(class) = parse_class_reference(p) else {
        return Absent;
    };
    if is_at_adjacent_word(p) || (has_field_prefix && is_at_spaced_field_name(p)) {
        let m = class.precede(p);
        parse_literal_name(p).ok();
        return Present(m.complete(p, L4G_FIELD_REFERENCE));
    }
    Present(class)
}

/// `true` at the `[` of a `[F:ALIAS]` or `[M:ALIAS]` reference, the classes that name a field or a mask column.
fn is_at_field_class(p: &mut L4gParser) -> bool {
    p.at(T!['['])
        && (is_nth_at_word(p, 1, "f") || is_nth_at_word(p, 1, "m"))
        && p.nth(2) == T![:]
        && !p.has_nth_preceding_whitespace(2)
}

/// `true` at a plain name that follows a `[F:ALIAS]` after blanks: `[F:ABC] FIELD`. Only a name counts; a keyword
/// (`Where`, `First`), a contextual keyword (`Prev`, `Curr`, `Titled`) or the control clause word `At` keeps its own
/// meaning.
fn is_at_spaced_field_name(p: &mut L4gParser) -> bool {
    p.at(IDENT) && !is_at_statement_end(p) && !is_nth_at_word(p, 0, "at")
}

/// `true` if the current token is a word that starts exactly where the previous token ended.
fn is_at_adjacent_word(p: &L4gParser) -> bool {
    is_at_any_word(p) && p.last_end() == Some(p.cur_range().start())
}

/// `func SCRIPT.FUNC(args)`, `func FUNC(args)`, `func =EXPRESSION with(args)`
fn parse_func_expression(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at_ts(token_set![T![func], T![fmet]]) {
        return Absent;
    }
    nested(p, |p| {
        let m = p.start();
        p.bump_any();

        if p.at(T![=]) {
            p.bump(T![=]);
            parse_postfix(p).or_add_diagnostic(p, expected_expression);
            p.eat(T![with]);
            parse_arguments(p).ok();
            return Present(m.complete(p, L4G_DYNAMIC_FUNC_EXPRESSION));
        }

        parse_qualified_name(p).ok();

        parse_arguments(p).ok();
        Present(m.complete(p, L4G_FUNC_EXPRESSION))
    })
}

/// `SCRIPT.FUNC`: names separated by dots.
pub(crate) fn parse_qualified_name(p: &mut L4gParser) -> ParsedSyntax {
    let m = p.start();
    NamePartList::default().parse_list(p);
    Present(m.complete(p, L4G_QUALIFIED_NAME))
}

/// `( expression, expression, ... )`
pub(crate) fn parse_arguments(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at(T!['(']) {
        return Absent;
    }
    nested(p, |p| {
        let m = p.start();
        p.bump(T!['(']);
        ExpressionList.parse_list(p);
        expect_token(p, T![')']);
        Present(m.complete(p, L4G_ARGUMENTS))
    })
}

/// `true` where an expression list stops: at the end of the statement, at a clause word, or at a `)`.
pub(crate) fn is_at_expression_list_end(p: &mut L4gParser) -> bool {
    is_at_statement_end(p) || p.at(T![')']) || p.at_ts(CLAUSE_SET)
}

/// `true` at a `,` or where an expression list stops: where a list of expressions goes on or stops.
pub(crate) fn is_at_comma_or_list_end(p: &mut L4gParser) -> bool {
    p.at(T![,]) || is_at_expression_list_end(p)
}

/// Expressions separated by commas.
#[derive(Default)]
pub(crate) struct ExpressionList;

impl ParseSeparatedList for ExpressionList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_EXPRESSION_LIST;

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        parse_expression(p)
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

/// Values that end at the first value no comma follows: a `When` clause, where the statement of the clause
/// may follow without a `:` (`When "A" Gosub LABEL`), and the clause of a loose instruction (`To 318 At 68`).
#[derive(Default)]
pub(crate) struct LooseValueList {
    parsed_a_value: bool,
}

impl ParseSeparatedList for LooseValueList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_EXPRESSION_LIST;

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        let element = parse_expression(p);
        self.parsed_a_value |= element.is_present();
        element
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        is_at_expression_list_end(p)
            || (self.parsed_a_value && p.last() != Some(COMMA) && !p.at(T![,]))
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

/// The bounds of one dimension: `(20)`, `(1..3)`, `(2, 3)`. A bound may be left out between two commas or before the
/// closing bracket: `(,)`, `(1..,)`.
#[derive(Default)]
pub(crate) struct DimensionBoundList;

impl ParseSeparatedList for DimensionBoundList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_DIMENSION_BOUND_LIST;

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        if p.at(T![,]) || (p.at(T![')']) && p.last() == Some(COMMA)) {
            return Present(p.start().complete(p, L4G_OMITTED_BOUND));
        }
        parse_expression(p)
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

/// Names separated by dots: `SCRIPT.FUNC`. The list ends at the first token that is not a dot after a name, so a call
/// with no arguments can be followed by an operator or a comma (`func SCRIPT.FUNC-1`, `F(func S.A, func S.B)`).
#[derive(Default)]
struct NamePartList {
    parsed_name: bool,
}

impl ParseSeparatedList for NamePartList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_NAME_PART_LIST;

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        self.parsed_name = true;
        parse_literal_name(p)
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        if self.parsed_name {
            return !p.at(T![.]);
        }
        p.at(T!['(']) || is_at_expression_list_end(p)
    }

    recover_into!(L4G_BOGUS_NAME_PART, expected_name, |p: &mut L4gParser| {
        p.at_ts(token_set![T![.], T!['(']]) || is_at_expression_list_end(p)
    });

    fn allow_empty(&self) -> bool {
        false
    }

    fn separating_element_kind(&mut self) -> Self::Kind {
        T![.]
    }
}
