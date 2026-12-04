//! Statements and blocks.
//!
//! A statement ends at a line end (`EOL`) or at a `:`. Those tokens are kept in the tree as
//! `L4gStatementSeparator` items of the statement list. Blocks close with their closing word. A closing word that is
//! missing is a diagnostic, not a failure: the block node is still built. Every list stops at the words that close or
//! continue a block, and at a `Subprog` or `Funprog`, so one missing terminator does not swallow the next subprogram.
//!
//! Every statement list is a `StatementList`, a `ParseNodeList`: the list owns where it ends, and the element is
//! `parse_statement`. After a statement that is not a block, `parse_statement` reports what is left on its line, so a
//! rule never has to.
//!
//! The rules are split by the kind of statement: `block` (program units, `If`, `Case`, loops), `declaration`,
//! `call` (calls and jumps), `typed` (a declaration with no scope word), `database` (database statements, locks and clauses) and `command` (loose instructions,
//! assignments, labels and expression statements).

mod block;
mod call;
mod command;
mod database;
mod declaration;
mod typed;

use super::parse_error::{
    clause_after_else, expected_statement, header_junk, stray_block_word, unexpected_in_statement,
};
use super::recovery::recover_into;
use super::{
    BLOCK_WORD_SET, Block, DATABASE_VERB_SET, DECLARATION_SCOPE_SET, DefaultUse, L4gParser,
    NAME_SET, default_use, is_at_name, is_at_statement_end, is_nth_at_case_default,
    is_nth_at_statement_end,
};
use biome_l4g_syntax::L4gSyntaxKind::{self, *};
use biome_l4g_syntax::is_command_verb;
use biome_parser::ParserProgress;
use biome_parser::diagnostic::ParseDiagnostic;
use biome_parser::parse_lists::ParseNodeList;
use biome_parser::prelude::ParsedSyntax::*;
use biome_parser::prelude::*;
use biome_rowan::TextRange;

pub(crate) use database::parse_clause_list;

/// Where a statement list is parsed. It decides which words end the list.
#[derive(Copy, Clone, PartialEq, Eq)]
pub(super) enum ListContext {
    /// The top level of a file: only the end of the file ends the list.
    File,
    /// The direct body of a `Subprog` or `Funprog`: `End` ends the list.
    Subprogram,
    /// The body of any other block.
    Block,
}

/// What a statement list holds. The statements after a label or a `Trbegin` are a list of their own, which ends at
/// more words than the block around it.
#[derive(Copy, Clone, PartialEq, Eq)]
enum Owner {
    /// A file, a unit or a block.
    Block,
    /// The statements of a label: they end before the next label, a program unit or an `End`, and after a `Return`.
    Label,
    /// The statements of a transaction: they end before a `Commit` or `Rollback` (which closes it), a label or a
    /// program unit, and after a `Return`.
    Transaction,
}

/// A list of statements, the body of a file, a unit, a block, a label or a transaction.
pub(super) struct StatementList {
    context: ListContext,
    owner: Owner,
    /// The body of an `Else`: an `Elsif` or a second `Else` is read as a bogus statement of the same body, so the `If`
    /// keeps its shape.
    else_body: bool,
    /// The header words (`If`, `Case`, ...) when the list starts on a header line: tokens left on that line are one
    /// bogus statement at the start of the list, with a diagnostic that names the header.
    header: Option<&'static str>,
    /// How many elements are not separators.
    statements: usize,
    /// The kind of the last of them. A label or a transaction that the list holds hands over the kind of its own last.
    last_statement: Option<L4gSyntaxKind>,
}

impl StatementList {
    fn new(context: ListContext) -> Self {
        Self {
            context,
            owner: Owner::Block,
            else_body: false,
            header: None,
            statements: 0,
            last_statement: None,
        }
    }

    /// The top level of a file.
    pub(super) fn file() -> Self {
        Self::new(ListContext::File)
    }

    /// The direct body of a `Subprog`, `Funprog`, `Fmethod` or `Method`.
    pub(super) fn subprogram() -> Self {
        Self::new(ListContext::Subprogram)
    }

    /// The body of a block with no header line (`Repeat`).
    pub(super) fn block() -> Self {
        Self::new(ListContext::Block)
    }

    /// The body of a block whose header is on the line before it.
    pub(super) fn header_body(header: &'static str) -> Self {
        Self {
            header: Some(header),
            ..Self::block()
        }
    }

    pub(super) fn else_body() -> Self {
        Self {
            else_body: true,
            ..Self::block()
        }
    }

    /// The statements that belong to a label or a `Trbegin` of this list: the same block around them.
    fn body_of(&self, owner: Owner) -> Self {
        Self {
            owner,
            else_body: self.else_body,
            ..Self::new(self.context)
        }
    }

    /// `true` if the list holds anything but separators.
    pub(super) fn has_statements(&self) -> bool {
        self.statements > 0
    }

    /// `true` if the last statement of the list is a `Goto`: control never falls off the end of the body.
    pub(super) fn ends_in_goto(&self) -> bool {
        self.last_statement == Some(L4G_GOTO_STATEMENT)
    }

    /// `true` at a word that ends this list before the block around it does.
    fn is_at_own_end(&self, p: &mut L4gParser) -> bool {
        let after_return = self.last_statement == Some(L4G_RETURN_STATEMENT);
        match self.owner {
            Owner::Block => false,
            Owner::Label => after_return || is_at_label(p) || p.at(END_KW) || is_at_unit_start(p),
            Owner::Transaction => {
                after_return
                    || p.at_ts(token_set![COMMIT_KW, ROLLBACK_KW])
                    || is_at_label(p)
                    || is_at_unit_start(p)
            }
        }
    }

    /// A label and the statements that belong to it.
    fn parse_label_block(&mut self, p: &mut L4gParser, label: CompletedMarker) -> CompletedMarker {
        let block = label.precede(p);
        let mut body = self.body_of(Owner::Label);
        body.parse_list(p);
        self.last_statement = body.last_statement.or(self.last_statement);
        block.complete(p, L4G_LABEL_BLOCK)
    }

    /// A `Trbegin`, the statements inside the transaction and the `Commit` or `Rollback` that closes it. A transaction
    /// that a label or a unit ends, or that the block around it ends, has no `end`: the closer is then a statement of
    /// the list around it.
    fn parse_transaction_block(
        &mut self,
        p: &mut L4gParser,
        begin: CompletedMarker,
    ) -> CompletedMarker {
        let block = begin.precede(p);
        let mut body = self.body_of(Owner::Transaction);
        body.parse_list(p);
        self.last_statement = body.last_statement.or(self.last_statement);
        let closed = p.at_ts(token_set![COMMIT_KW, ROLLBACK_KW]);
        if closed {
            database::parse_database_statement(p).ok();
            self.last_statement = Some(L4G_DATABASE_STATEMENT);
        }
        let block = block.complete(p, L4G_TRANSACTION_BLOCK);
        if closed {
            finish_statement(p, block)
        } else {
            block
        }
    }
}

impl ParseNodeList for StatementList {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_STATEMENT_LIST;

    /// One statement or one separator. `parse_statement` always consumes a token, so the element is always present.
    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        if let Some(header) = self.header.take()
            && is_at_header_junk(p)
        {
            self.statements += 1;
            return Present(parse_header_junk(p, header));
        }
        if self.else_body && p.at_ts(token_set![ELSIF_KW, ELSE_KW]) {
            self.statements += 1;
            return Present(parse_clause_after_else(p));
        }
        let opens_transaction = p.at(TRBEGIN_KW);
        let Present(statement) = parse_statement(p) else {
            return Absent;
        };
        let kind = statement.kind(p);
        if kind == L4G_STATEMENT_SEPARATOR {
            return Present(statement);
        }
        self.statements += 1;
        self.last_statement = Some(kind);
        Present(match kind {
            L4G_LABEL_STATEMENT => self.parse_label_block(p, statement),
            L4G_DATABASE_STATEMENT if opens_transaction => p
                .with_nesting(|p| self.parse_transaction_block(p, statement.clone()))
                .unwrap_or(statement),
            _ => statement,
        })
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        self.is_at_own_end(p)
            || (self.context != ListContext::File
                && !(self.else_body && p.at_ts(token_set![ELSIF_KW, ELSE_KW]))
                && is_at_block_word(p, self.context))
    }

    recover_into!(L4G_BOGUS_STATEMENT, expected_statement, is_at_statement_end);
}

/// The body of a one-line `If c Then stmt`: always the first statement, then the rest only when the body goes on.
#[derive(Default)]
pub(super) struct OneLineBody {
    parsed: usize,
    /// `true` when more than the first statement belongs to the body.
    continues: bool,
    /// `true` when the body goes on after the line, so a closing word is due.
    goes_on_below: bool,
}

impl OneLineBody {
    /// `false` when the body goes on after the line, so a closing word is due.
    pub(super) fn closed_on_line(&self) -> bool {
        !self.goes_on_below
    }

    /// After the first statement: the body is that statement alone, unless it goes on.
    ///
    /// - `If c Then a : b : Endif`: an `Endif` closes the same line, so every statement up to it is in the body.
    /// - `If c Then a :` and the block goes on below: the body goes on after the line, so an `Endif` is due.
    /// - `If c Then a` and an `Else` or `Elsif` on the next line: the body ends, and the clause follows.
    fn decide(&mut self, p: &mut L4gParser) {
        if p.at(COLON) && p.has_endif_on_line() {
            self.continues = true;
        } else if (p.at(COLON) && p.nth(1) == EOL)
            || (p.at(EOL) && matches!(p.nth(1), ELSE_KW | ELSIF_KW))
        {
            self.continues = true;
            self.goes_on_below = true;
        }
    }
}

impl ParseNodeList for OneLineBody {
    type Kind = L4gSyntaxKind;
    type Parser<'source> = L4gParser<'source>;

    const LIST_KIND: Self::Kind = L4G_STATEMENT_LIST;

    fn parse_element(&mut self, p: &mut Self::Parser<'_>) -> ParsedSyntax {
        self.parsed += 1;
        let statement = parse_statement(p);
        if self.parsed == 1 {
            self.decide(p);
        }
        statement
    }

    fn is_at_list_end(&self, p: &mut Self::Parser<'_>) -> bool {
        self.parsed > 0 && (!self.continues || is_at_block_word(p, ListContext::Block))
    }

    recover_into!(L4G_BOGUS_STATEMENT, expected_statement, is_at_statement_end);
}

/// `true` at a word that starts a program unit: `Subprog` and `Funprog`, or `Fmethod` and `Method` followed by a name.
fn is_at_unit_start(p: &mut L4gParser) -> bool {
    match p.cur() {
        SUBPROG_KW | FUNPROG_KW => true,
        METHOD_KW | FMETHOD_KW => {
            NAME_SET.contains(p.nth(1)) && matches!(p.nth(2), L_PAREN | EOL | COLON | EOF)
        }
        _ => false,
    }
}

/// The block that a closing word closes or continues.
fn block_of_closer(kind: L4gSyntaxKind) -> Option<Block> {
    match kind {
        ELSIF_KW | ELSE_KW | ENDIF_KW => Some(Block::If),
        WHEN_KW | ENDCASE_KW | DEFAULT_KW => Some(Block::Case),
        WEND_KW => Some(Block::While),
        UNTIL_KW => Some(Block::Repeat),
        NEXT_KW => Some(Block::For),
        _ => None,
    }
}

/// `true` at a word that closes or continues a block that is open, and so ends the statement list around it. A closing
/// word with no open block is a stray statement in place, and the list goes on.
fn is_at_block_word(p: &mut L4gParser, context: ListContext) -> bool {
    let kind = p.cur();
    if BLOCK_WORD_SET.contains(kind) {
        // `Default File [X]` declares a file; it does not start the `Default` clause of a `Case`.
        if kind == DEFAULT_KW && !is_nth_at_case_default(p, 0) {
            return false;
        }
        return block_of_closer(kind).is_some_and(|block| p.is_block_open(block));
    }
    match kind {
        SUBPROG_KW | FUNPROG_KW | METHOD_KW | FMETHOD_KW => is_at_unit_start(p),
        END_KW => end_closes_unit(p, context),
        _ => false,
    }
}

/// `true` if the `End` at the cursor closes the subprogram that is open. There are three cases:
///
/// - It is the direct body of the subprogram: it closes it wherever it sits on its line. Real code writes
///   `Call X From Y : End`, so no line-start rule applies here.
/// - It starts its line and the next line starts a unit or ends the file: it closes the subprogram even inside a
///   block that is not closed, so a missing `Endif` does not swallow it.
/// - Anything else is a statement: `End value` returns.
fn end_closes_unit(p: &mut L4gParser, context: ListContext) -> bool {
    if !p.is_block_open(Block::Subprogram) {
        return false;
    }
    if context == ListContext::Subprogram || p.innermost_block() == Some(Block::Subprogram) {
        return true;
    }
    if !matches!(p.last(), None | Some(EOL)) {
        return false;
    }
    matches!(
        p.first_token_of_next_line(),
        SUBPROG_KW | FUNPROG_KW | METHOD_KW | FMETHOD_KW | EOF
    )
}

pub(crate) fn parse_root(p: &mut L4gParser) -> CompletedMarker {
    let m = p.start();

    p.eat(UNICODE_BOM);

    StatementList::file().parse_list(p);

    p.expect(EOF);

    m.complete(p, L4G_ROOT)
}

/// `true` at a statement that holds other statements, and so counts one level of nesting.
fn opens_nested_block(p: &mut L4gParser) -> bool {
    match p.cur() {
        SUBPROG_KW | FUNPROG_KW | IF_KW | CASE_KW | FOR_KW | WHILE_KW | REPEAT_KW => true,
        METHOD_KW | FMETHOD_KW => is_at_unit_start(p),
        _ => false,
    }
}

/// Parses one statement or one separator. Always consumes at least one token. A statement that holds other statements
/// counts one level of nesting; past `MAX_DEPTH` the rest of its line is one bogus statement.
pub(super) fn parse_statement(p: &mut L4gParser) -> ParsedSyntax {
    if !opens_nested_block(p) {
        return parse_statement_by_word(p);
    }
    p.with_nesting(parse_statement_by_word).unwrap_or_else(|| {
        let m = p.start();
        p.bump_any();
        skip_to_statement_end(p);
        Present(m.complete(p, L4G_BOGUS_STATEMENT))
    })
}

/// `true` at a label: `$LABEL`, or a name alone on its line that is not an instruction.
fn is_at_label(p: &mut L4gParser) -> bool {
    p.at(L4G_LABEL_LITERAL)
        || p.at(IDENT) && is_nth_at_statement_end(p, 1) && !is_command_verb(p.cur_text())
}

/// The rule for the word at the cursor, one arm per kind of statement. A statement that ends where its own rule ends
/// (a separator, a label, a block, which looks for junk when it was closed) is returned as it is; any other is
/// followed by the check for what is left on its line.
fn parse_statement_by_word(p: &mut L4gParser) -> ParsedSyntax {
    match p.cur() {
        EOL | COLON => parse_separator(p),
        _ if is_at_label(p) => parse_label_statement(p),
        _ if is_at_unit_start(p) => block::parse_subprog(p),
        IF_KW => block::parse_if(p),
        CASE_KW => block::parse_case(p),
        FOR_KW => block::parse_for(p),
        WHILE_KW => block::parse_while(p),
        REPEAT_KW => block::parse_repeat(p),
        _ => parse_flat_statement(p).map(|statement| finish_statement(p, statement)),
    }
}

/// A statement that holds no other statements, by the word at the cursor.
fn parse_flat_statement(p: &mut L4gParser) -> ParsedSyntax {
    let kind = p.cur();
    match kind {
        END_KW => block::parse_end_clause(p),
        CALL_KW => call::parse_call(p),
        GOSUB_KW | GOTO_KW => call::parse_label_jump(p),
        RETURN_KW => call::parse_return(p),
        ONERRGO_KW | ONINTGO_KW => call::parse_on_error(p),
        IDENT if call::is_at_on_event(p) => call::parse_on_event(p),
        TITLED_KW if declaration::is_at_titled_statement(p) => {
            declaration::parse_titled_statement(p)
        }
        MASK_KW => declaration::parse_mask_declaration(p),
        DEFAULT_KW => match default_use(p.nth(1)) {
            DefaultUse::CaseClause => parse_stray_block_word(p),
            DefaultUse::Mask => declaration::parse_mask_declaration(p),
            DefaultUse::File => declaration::parse_file_declaration(p),
            DefaultUse::Scope => declaration::parse_declaration(p),
            DefaultUse::Alias => command::parse_command(p),
        },
        _ if DECLARATION_SCOPE_SET.contains(kind) => match p.nth(1) {
            MASK_KW => declaration::parse_mask_declaration(p),
            FILE_KW if matches!(kind, LOCAL_KW | GLOBAL_KW) => {
                declaration::parse_file_declaration(p)
            }
            _ => declaration::parse_declaration(p),
        },
        _ if typed::is_at_typed_declaration(p) => typed::parse_typed_declaration(p),
        LOCK_KW | UNLOCK_KW => database::parse_lock(p),
        _ if DATABASE_VERB_SET.contains(kind) => database::parse_database_statement(p),
        _ if BLOCK_WORD_SET.contains(kind) => parse_stray_block_word(p),
        FUNC_KW | FMET_KW | L_BRACK => command::parse_simple_statement(p),
        _ if is_at_name(p) => command::parse_simple_statement(p),
        _ => parse_unknown_statement(p),
    }
}

fn parse_separator(p: &mut L4gParser) -> ParsedSyntax {
    if !p.at_ts(token_set![EOL, COLON]) {
        return Absent;
    }
    let m = p.start();
    p.bump_any();
    Present(m.complete(p, L4G_STATEMENT_SEPARATOR))
}

/// A label is a statement of its own; whatever follows on the line is the next statement.
fn parse_label_statement(p: &mut L4gParser) -> ParsedSyntax {
    if !is_at_label(p) {
        return Absent;
    }
    let m = p.start();
    super::expression::parse_label_binding(p).ok();
    Present(m.complete(p, L4G_LABEL_STATEMENT))
}

/// Reports `diagnostic` at the current token, then reads the statement to its end as one bogus node that starts at `m`.
pub(super) fn parse_bogus_statement(
    p: &mut L4gParser,
    m: Marker,
    diagnostic: impl FnOnce(&L4gParser, TextRange) -> ParseDiagnostic,
) -> CompletedMarker {
    let range = p.cur_range();
    let diagnostic = diagnostic(p, range);
    p.error(diagnostic);
    p.bump_any();
    skip_to_statement_end(p);
    m.complete(p, L4G_BOGUS_STATEMENT)
}

/// A closing word with no block to close, at the top level.
fn parse_stray_block_word(p: &mut L4gParser) -> ParsedSyntax {
    let word = p.cur_text().to_string();
    let m = p.start();
    Present(parse_bogus_statement(p, m, |p, range| {
        stray_block_word(p, &word, range)
    }))
}

/// A token that cannot start a statement.
pub(super) fn parse_unknown_statement(p: &mut L4gParser) -> ParsedSyntax {
    let m = p.start();
    Present(parse_bogus_statement(p, m, expected_statement))
}

/// An `Elsif` or a second `Else` in the body of an `Else`: one diagnostic, and the clause is read as a bogus
/// statement of the same body.
fn parse_clause_after_else(p: &mut L4gParser) -> CompletedMarker {
    let word = if p.at(ELSIF_KW) { "Elsif" } else { "Else" };
    let m = p.start();
    parse_bogus_statement(p, m, |p, range| clause_after_else(p, word, range))
}

/// `true` at tokens that cannot start a statement, left on the header line (`If A )`).
fn is_at_header_junk(p: &mut L4gParser) -> bool {
    let starts_statement =
        matches!(p.cur(), IDENT | L_BRACK | L4G_LABEL_LITERAL) || p.cur().is_any_keyword();
    !p.at(EOF) && !is_at_statement_end(p) && !starts_statement
}

fn parse_header_junk(p: &mut L4gParser, header: &str) -> CompletedMarker {
    let m = p.start();
    parse_bogus_statement(p, m, |p, range| header_junk(p, header, range))
}

/// Consumes tokens up to the end of the statement. They become children of the bogus node being built.
pub(super) fn skip_to_statement_end(p: &mut L4gParser) {
    let mut progress = ParserProgress::default();
    while !p.at(EOF) && !is_at_statement_end(p) {
        progress.assert_progressing(p);
        p.bump_any();
    }
}

/// Completes a statement. Tokens that follow on the same statement and belong to nothing turn the statement into a
/// bogus node, with a diagnostic, so a statement the grammar does not know never fails the parse.
fn finish_statement(p: &mut L4gParser, statement: CompletedMarker) -> CompletedMarker {
    if p.at(EOF) || is_at_statement_end(p) {
        return statement;
    }
    // The statement is complete: the junk after it is a bogus sibling, so the typed statement keeps its shape.
    let m = p.start();
    let range = p.cur_range();
    p.error(unexpected_in_statement(p, range));
    skip_to_statement_end(p);
    m.complete(p, L4G_BOGUS_STATEMENT)
}

/// Completes a block that has a closing word. When the closer was there, the junk after it is reported; when it was
/// missing the block ends where the list ended, and there is nothing to check.
pub(super) fn complete_block(
    p: &mut L4gParser,
    block: Marker,
    kind: L4gSyntaxKind,
    closed: bool,
) -> CompletedMarker {
    let completed = block.complete(p, kind);
    if closed {
        finish_statement(p, completed)
    } else {
        completed
    }
}
