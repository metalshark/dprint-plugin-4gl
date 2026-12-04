//! Loose instructions, assignments, labels and expression statements.

use super::{parse_bogus_statement, parse_unknown_statement};
use crate::parser::expression::{
    LooseValueList, parse_expression, parse_expression_rest, parse_postfix,
};
use crate::parser::parse_error::{command_needs_operand, expected_expression, unknown_statement};
use crate::parser::{ASSIGNMENT_OPERATOR_SET, CLAUSE_SET, L4gParser, is_at_statement_end};
use biome_l4g_syntax::L4gSyntaxKind::{self, *};
use biome_l4g_syntax::{T, is_command_verb};
use biome_parser::ParserProgress;
use biome_parser::parse_lists::ParseSeparatedList;
use biome_parser::prelude::ParsedSyntax::*;
use biome_parser::prelude::*;

/// The instructions that have no form without an operand, and what each one takes. Every other instruction may stand
/// alone.
const VERBS_THAT_NEED_AN_OPERAND: [(&str, &str); 3] = [
    ("raz", "the variables or classes to reset"),
    ("iomode", "a parameter, a value and a `Using` clause"),
    ("system", "the order to run"),
];

/// What the instruction `verb` must be given, or `None` when it may stand alone.
fn operand_needed(verb: &str) -> Option<&'static str> {
    VERBS_THAT_NEED_AN_OPERAND
        .iter()
        .find(|(name, _)| verb.eq_ignore_ascii_case(name))
        .map(|(_, operand)| *operand)
}

/// An instruction that has no typed shape: a verb, then loose arguments. An argument is an expression, a clause, a
/// comma or an `=`, in the order they were written, because many instructions take modifier words
/// (`Columns [SOH](A, B) Extended`, `Iomode adxirs "" Using [F]`, `Close Local File [ADW]`).
pub(super) fn parse_command(p: &mut L4gParser) -> ParsedSyntax {
    let m = p.start();
    let verb_range = p.cur_range();
    let operand = operand_needed(p.cur_text());
    p.bump_any();
    let first_argument = p.cur_range().start();

    let arguments = p.start();
    let mut progress = ParserProgress::default();
    while !p.at(EOF) && !is_at_statement_end(p) {
        progress.assert_progressing(p);
        match p.cur() {
            kind if CLAUSE_SET.contains(kind) || kind == FOR_KW => {
                let clause = p.start();
                p.bump_any();
                LooseValueList::default().parse_list(p);
                clause.complete(p, L4G_COMMAND_CLAUSE);
            }
            T![,] | T![=] => {
                let punctuation = p.start();
                p.bump_any();
                punctuation.complete(p, L4G_COMMAND_PUNCTUATION);
            }
            _ => {
                if parse_expression(p).is_absent() {
                    // A token that cannot start an expression, such as a stray `)`.
                    let bogus = p.start();
                    let range = p.cur_range();
                    p.error(expected_expression(p, range));
                    p.bump_any();
                    bogus.complete(p, L4G_BOGUS_EXPRESSION);
                }
            }
        }
    }
    let has_arguments = p.cur_range().start() != first_argument;
    arguments.complete(p, L4G_COMMAND_ARGUMENT_LIST);

    if let (false, Some(operand)) = (has_arguments, operand) {
        let verb = p.text(verb_range).to_string();
        p.error(command_needs_operand(p, &verb, operand, verb_range));
    }

    Present(m.complete(p, L4G_COMMAND_STATEMENT))
}

/// A statement that starts with a name, a `[..]` reference or `func`: a command, an assignment or an expression.
/// Anything else that follows is an unknown statement. A name alone on its line is a label, which `parse_statement`
/// reads before this.
pub(super) fn parse_simple_statement(p: &mut L4gParser) -> ParsedSyntax {
    // A verb followed by an assignment operator is an assignment: `LOOP = 1`.
    if p.at(T![ident])
        && is_command_verb(p.cur_text())
        && !ASSIGNMENT_OPERATOR_SET.contains(p.nth(1))
    {
        return parse_command(p);
    }

    let Present(target) = parse_postfix(p) else {
        return parse_unknown_statement(p);
    };

    if p.at_ts(ASSIGNMENT_OPERATOR_SET) && is_assignable(target.kind(p)) {
        let m = target.precede(p);
        p.bump_any();
        parse_expression(p).or_add_diagnostic(p, expected_expression);
        return Present(m.complete(p, L4G_ASSIGNMENT_STATEMENT));
    }

    let expression = parse_expression_rest(p, target);
    let is_bare_name = expression.kind(p) == L4G_NAME_REFERENCE;
    let m = expression.precede(p);
    if !p.at(EOF) && !is_at_statement_end(p) && is_bare_name {
        // `Foo Bar`: the first word is not a known instruction.
        return Present(parse_bogus_statement(p, m, unknown_statement));
    }
    Present(m.complete(p, L4G_EXPRESSION_STATEMENT))
}

fn is_assignable(kind: L4gSyntaxKind) -> bool {
    matches!(
        kind,
        L4G_NAME_REFERENCE
            | L4G_FIELD_REFERENCE
            | L4G_CLASS_REFERENCE
            | L4G_CALL_EXPRESSION
            | L4G_MEMBER_EXPRESSION
    )
}
