//! Diagnostics. One style throughout: a message of one sentence that ends with a full stop, and the advice, when there
//! is any, as a hint. A line end is named "the end of the line", with an empty range at the line end, so a diagnostic
//! never spans into the next line. Diagnostics are made in source order.

use crate::parser::L4gParser;
use biome_l4g_syntax::L4gSyntaxKind;
use biome_parser::Parser;
use biome_parser::diagnostic::ParseDiagnostic;
use biome_parser::prelude::TokenSource;
use biome_rowan::TextRange;
use std::fmt::Display;

/// What the parser found at `range`, for a message: the end of the file, the end of the line or the token text. A
/// range that is not on a character boundary reads as the end of the line, so a message never panics.
fn found(p: &L4gParser, range: TextRange) -> String {
    let text = p.source().text();
    let start = usize::from(range.start());
    if start >= text.len() {
        return "the end of the file".to_string();
    }
    let end = usize::from(range.end()).min(text.len());
    match text.get(start..end) {
        Some(slice) if !slice.is_empty() && !slice.starts_with(['\n', '\r']) => {
            format!("`{slice}`")
        }
        _ => "the end of the line".to_string(),
    }
}

/// `Expected {what}, found {found}.`, where `what` includes its article.
fn expected(p: &L4gParser, what: impl Display, range: TextRange) -> ParseDiagnostic {
    p.err_builder(
        format!("Expected {what}, found {}.", found(p, range)),
        range,
    )
}

pub(crate) fn expected_expression(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    expected(p, "an expression", range)
}

pub(crate) fn expected_name(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    expected(p, "a name", range)
}

pub(crate) fn expected_label(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    expected(p, "a label or a name", range)
}

pub(crate) fn expected_declarator(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    expected(p, "a declarator", range)
}

pub(crate) fn expected_statement(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    expected(p, "a statement", range)
}

/// Eats `kind`, or reports that it was expected here. Returns `true` if it was there.
pub(crate) fn expect_token(p: &mut L4gParser, kind: L4gSyntaxKind) -> bool {
    if p.eat(kind) {
        return true;
    }
    let range = p.cur_range();
    let text = kind.to_string().unwrap_or("token");
    p.error(expected(p, format_args!("`{text}`"), range));
    false
}

/// A block that has no closer. The diagnostic sits at the point where the closer was expected, which keeps the
/// diagnostics in source order; the opener is a detail.
pub(crate) fn unclosed_block(
    p: &L4gParser,
    opener: &str,
    closer: &str,
    opener_range: TextRange,
) -> ParseDiagnostic {
    let here = TextRange::empty(p.cur_range().start());
    p.err_builder(
        format!("`{opener}` is never closed: expected `{closer}`."),
        here,
    )
    .with_detail(opener_range, format!("`{opener}` starts here."))
}

pub(crate) fn unexpected_in_statement(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    p.err_builder(
        format!("Unexpected {} after a complete statement.", found(p, range)),
        range,
    )
    .with_hint("Separate statements with a line end or a `:`.")
}

pub(crate) fn unknown_statement(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    p.err_builder("Unknown statement.", range)
        .with_hint("A statement is an assignment, a label, a block, a database statement or a known instruction.")
}

pub(crate) fn stray_block_word(p: &L4gParser, word: &str, range: TextRange) -> ParseDiagnostic {
    p.err_builder(format!("Stray `{word}` outside its block."), range)
}

pub(crate) fn missing_using_clause(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    p.err_builder("An `Instance` declaration needs a `Using` clause.", range)
        .with_hint("The `Using` clause names the class of the instance.")
}

pub(crate) fn end_returns_no_value(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    p.err_builder("`End` of a `Subprog` returns no value.", range)
        .with_hint("Write `End` alone, or use a `Funprog`.")
}

pub(crate) fn header_junk(p: &L4gParser, header: &str, range: TextRange) -> ParseDiagnostic {
    p.err_builder(format!("Unexpected token in the `{header}` header."), range)
        .with_hint("A header ends at the end of the line or at a `:`.")
}

/// `word` is `Elsif` or `Else`.
pub(crate) fn clause_after_else(p: &L4gParser, word: &str, range: TextRange) -> ParseDiagnostic {
    p.err_builder(format!("`{word}` cannot follow an `Else`."), range)
        .with_hint("An `If` has one `Else`, and it comes last.")
}

pub(crate) fn statements_before_when(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    p.err_builder("A `Case` has statements before its first `When`.", range)
        .with_hint("Put every statement under a `When` clause.")
}

pub(crate) fn two_default_clauses(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    p.err_builder("A `Case` has two `Default` clauses.", range)
}

pub(crate) fn when_after_default(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    p.err_builder("A `When` clause cannot follow `When Default`.", range)
}

pub(crate) fn when_needs_value(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    p.err_builder("A `When` clause needs at least one value.", range)
}

pub(crate) fn bare_default_clause(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    p.err_builder("A default clause is `When Default`.", range)
}

pub(crate) fn next_takes_variable(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    p.err_builder("`Next` takes the loop variable, not a literal.", range)
        .with_hint("Write `Next I` for `For I = ...`, or `Next` alone.")
}

pub(crate) fn index_loop_needs_to(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    p.err_builder("An index loop needs a `To` bound.", range)
}

/// What is wrong with an instruction: `` `{verb}` {problem}. ``, with the advice as a hint. `verb` is the text of the
/// instruction as written. The instruction diagnostics below differ only in `problem` and `hint`.
fn verb_diagnostic(
    p: &L4gParser,
    verb: &str,
    problem: impl Display,
    hint: &str,
    range: TextRange,
) -> ParseDiagnostic {
    p.err_builder(format!("`{verb}` {problem}."), range)
        .with_hint(hint)
}

/// `verb` is the text of the instruction as written, `operand` says what it takes.
pub(crate) fn command_needs_operand(
    p: &L4gParser,
    verb: &str,
    operand: &str,
    range: TextRange,
) -> ParseDiagnostic {
    verb_diagnostic(
        p,
        verb,
        format_args!("needs {operand}"),
        "See the instruction's page on the Sage developer portal for its syntax.",
        range,
    )
}

pub(crate) fn declaration_needs_type(
    p: &L4gParser,
    scope: &str,
    range: TextRange,
) -> ParseDiagnostic {
    p.err_builder(format!("`{scope}` needs a type before the name."), range)
        .with_hint("Write a type keyword such as `Integer`, `Char` or `Decimal`, for example `Local Integer A`.")
}

pub(crate) fn where_takes_one_condition(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    p.err_builder("`Where` takes one condition.", range)
        .with_hint("Join conditions with `&` or `|`.")
}

pub(crate) fn order_needs_by_or_with(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    p.err_builder("Expected `By` or `With` after `Order`.", range)
}

/// The Commit and Rollback pages give the instructions no argument.
pub(crate) fn transaction_takes_no_arguments(
    p: &L4gParser,
    verb: &str,
    range: TextRange,
) -> ParseDiagnostic {
    verb_diagnostic(
        p,
        verb,
        "takes no arguments",
        "Name the tables in `Trbegin`, not in `Commit` or `Rollback`.",
        range,
    )
}

/// The Trbegin page gives `TABLE_LIST` as required.
pub(crate) fn trbegin_needs_tables(p: &L4gParser, verb: &str, range: TextRange) -> ParseDiagnostic {
    verb_diagnostic(
        p,
        verb,
        "needs the tables it covers",
        "Write a list of tables or aliases after `Trbegin`, for example `Trbegin [ALIAS]`.",
        range,
    )
}

pub(crate) fn trbegin_takes_tables(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    p.err_builder("`Trbegin` takes tables, not a literal.", range)
        .with_hint(
            "Write a table name or the class of an opened table, for example `Trbegin [ALIAS]`.",
        )
}

pub(crate) fn mode_not_taken(p: &L4gParser, verb: &str, range: TextRange) -> ParseDiagnostic {
    verb_diagnostic(
        p,
        verb,
        "does not take a read mode",
        "Only `Read`, `Readlock`, `Rewrite` and `Delete` take `First`, `Last`, `Next`, `Prev` or `Curr`.",
        range,
    )
}

pub(crate) fn filter_needs_table(p: &L4gParser, verb: &str, range: TextRange) -> ParseDiagnostic {
    verb_diagnostic(
        p,
        verb,
        "needs the table it filters",
        "Write the class of an opened table, for example `Filter [ALIAS]`.",
        range,
    )
}

pub(crate) fn link_needs_with_or_as(
    p: &L4gParser,
    verb: &str,
    range: TextRange,
) -> ParseDiagnostic {
    verb_diagnostic(
        p,
        verb,
        "needs a `With` or an `As` clause",
        "Write `Link TABLE As [ALIAS]` or `Link TABLE With COLUMN = value`.",
        range,
    )
}

pub(crate) fn update_needs_with(p: &L4gParser, verb: &str, range: TextRange) -> ParseDiagnostic {
    verb_diagnostic(
        p,
        verb,
        "needs a `With` clause",
        "Write the columns to change: `Update [ALIAS] With COLUMN = value`.",
        range,
    )
}

pub(crate) fn execsql_needs_from_and_sql(
    p: &L4gParser,
    verb: &str,
    range: TextRange,
) -> ParseDiagnostic {
    verb_diagnostic(
        p,
        verb,
        "needs a `From` and a `Sql` clause",
        "Write `Execsql From \"FOLDER\" Sql \"statement\"`.",
        range,
    )
}

pub(crate) fn lock_needs_target(p: &L4gParser, range: TextRange) -> ParseDiagnostic {
    p.err_builder("`Lock` needs a table or a symbol.", range).with_hint(
        "Write `Lock [ALIAS]`, `Lock SYMBOL` or `Lock = EXPRESSION`, as the Lock page documents.",
    )
}
