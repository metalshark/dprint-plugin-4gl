//! SQL text assembled from the pieces a script joins with `+`.
//!
//! A statement such as `Execsql From "5" Sql SQLTEXT` runs the text held in a variable, and the variable is built by
//! assignments (`SQLTEXT = "select a from "`, `SQLTEXT = SQLTEXT + X`). The assembled text joins, in source order, the
//! assignments of the same program unit written before the statement, from the last `=` to the whole variable that does
//! not start with the variable itself (an assignment to one element, `SQLTEXT(2) = ...`, adds to the text). In a label
//! outside every program unit, which runs in the main body's scope, the main body's assignments come first unless the
//! label sets the text afresh. The text stops taking assignments at [`MAX_ASSEMBLED_LEN`] bytes. In the result,
//! literal pieces are kept and every variable piece is replaced by [`PLACEHOLDER`]. Each piece keeps the source range it
//! came from, so a rule can report a range inside the string it is about.

use crate::events::ExecsqlKind;
use crate::sql::{PLACEHOLDER, SqlDialect, SqlFacts, SqlTokens, analyse_for};
use biome_l4g_syntax::syntax_ext::{L4gClassKind, L4gStringValue, normalize_name};
use biome_l4g_syntax::{AnyL4gExpression, L4gSyntaxKind};
use biome_rowan::{AstNode, TextRange};
use std::ops::Range;

/// What a piece of assembled text is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SqlPieceKind {
    /// A string literal (or a number) written in the script. `string` is `None` for a number.
    Literal { string: Option<L4gStringValue> },
    /// A variable piece. `names` are the names the piece reads, upper case.
    Placeholder { names: Vec<String> },
    /// A space between two assignments. It has no source range.
    Separator,
}

/// One piece of the assembled text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqlPiece {
    /// Where the piece is in [`SqlStatement::text`].
    pub assembled: Range<usize>,
    /// The source range of the piece (a literal token or the expression of a placeholder).
    pub source: Option<TextRange>,
    pub kind: SqlPieceKind,
    /// `true` for a placeholder that reads a marked name. Set by the model once taint is known.
    pub marked: bool,
}

/// Where the SQL text of a statement comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlSource {
    /// A literal or a concatenation written in the statement.
    Expression,
    /// A variable, built by assignments earlier in the same program unit.
    Variable,
}

/// The SQL one `Execsql` or `For ... Sql` statement runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqlStatement {
    /// The range of the statement.
    pub range: TextRange,
    /// `Execsql`, or the `Sql` clause of a `For` loop.
    pub kind: ExecsqlKind,
    pub source: SqlSource,
    /// The variable that holds the text, upper case.
    pub variable: Option<String>,
    /// The database selector in the `From` clause, when it is a literal.
    pub from: Option<String>,
    /// The assembled text, with a placeholder for every variable piece. It is not trimmed, so piece offsets hold.
    pub text: String,
    pub pieces: Vec<SqlPiece>,
    pub tokens: SqlTokens,
    pub facts: SqlFacts,
    /// `true` when any placeholder reads a marked name.
    pub marked: bool,
}

impl SqlStatement {
    pub fn dialect(&self) -> SqlDialect {
        SqlDialect::from_selector(self.from.as_deref())
    }

    /// The source range of `local`, a byte range of [`Self::text`]. `None` when it falls on a separator or a placeholder.
    pub fn source_range(&self, local: Range<usize>) -> Option<TextRange> {
        let piece = self
            .pieces
            .iter()
            .find(|p| p.assembled.start <= local.start && local.end <= p.assembled.end)?;
        match &piece.kind {
            SqlPieceKind::Literal {
                string: Some(string),
            } => Some(string.source_range(
                local.start - piece.assembled.start..local.end - piece.assembled.start,
            )),
            SqlPieceKind::Literal { string: None } | SqlPieceKind::Placeholder { .. } => {
                piece.source
            }
            SqlPieceKind::Separator => None,
        }
    }
}

/// The length in bytes past which the text of a variable takes no further assignment. A script that appends to one
/// variable and runs it after every append would otherwise assemble every earlier piece again for each statement; with
/// the bound, each statement costs at most this much.
pub const MAX_ASSEMBLED_LEN: usize = 4096;

/// Text under construction.
#[derive(Debug, Default)]
pub(crate) struct Assembly {
    pub text: String,
    pub pieces: Vec<SqlPiece>,
}

/// A value assigned to a variable: `X = value` or `X += value`.
#[derive(Debug, Clone)]
pub(crate) struct VariableAssignment {
    pub value: AnyL4gExpression,
    /// `true` for `+=`, which has no self-reference to drop.
    pub appends: bool,
}

impl Assembly {
    fn push_literal(&mut self, text: &str, source: TextRange, string: Option<L4gStringValue>) {
        let start = self.text.len();
        self.text.push_str(text);
        self.pieces.push(SqlPiece {
            assembled: start..self.text.len(),
            source: Some(source),
            kind: SqlPieceKind::Literal { string },
            marked: false,
        });
    }

    fn push_placeholder(&mut self, names: Vec<String>, source: TextRange) {
        let start = self.text.len();
        self.text.push(' ');
        self.text.push_str(PLACEHOLDER);
        self.text.push(' ');
        self.pieces.push(SqlPiece {
            assembled: start..self.text.len(),
            source: Some(source),
            kind: SqlPieceKind::Placeholder { names },
            marked: false,
        });
    }

    fn push_separator(&mut self) {
        let start = self.text.len();
        self.text.push(' ');
        self.pieces.push(SqlPiece {
            assembled: start..self.text.len(),
            source: None,
            kind: SqlPieceKind::Separator,
            marked: false,
        });
    }

    /// Appends the pieces of `expression`. A leading reference to `self_name` is a continuation, not a piece.
    pub(crate) fn push_expression(
        &mut self,
        expression: &AnyL4gExpression,
        self_name: Option<&str>,
    ) {
        let mut leaves = Vec::new();
        flatten_plus(expression, &mut leaves);
        let skip = usize::from(self_name.is_some_and(|name| continues(expression, name)));
        for leaf in &leaves[skip..] {
            let range = leaf.syntax().text_trimmed_range();
            match leaf {
                AnyL4gExpression::L4gStringLiteralExpression(s) => match s.string_value() {
                    Some(value) => {
                        let text = value.text.clone();
                        self.push_literal(&text, range, Some(value));
                    }
                    None => self.push_placeholder(Vec::new(), range),
                },
                AnyL4gExpression::L4gNumberLiteralExpression(n) => {
                    let text = n
                        .value_token()
                        .map_or_default(|t| t.text_trimmed().to_string());
                    self.push_literal(&text, range, None);
                }
                other => self.push_placeholder(names_in(other), range),
            }
        }
    }

    /// Appends assignments of a variable, with a space between assignments, until the text holds [`MAX_ASSEMBLED_LEN`]
    /// bytes.
    pub(crate) fn push_assignments<'a>(
        &mut self,
        variable: &str,
        assignments: impl IntoIterator<Item = &'a VariableAssignment>,
    ) {
        for (index, assignment) in assignments.into_iter().enumerate() {
            if self.text.len() >= MAX_ASSEMBLED_LEN {
                break;
            }
            if index > 0 {
                self.push_separator();
            }
            let self_name = (!assignment.appends).then_some(variable);
            self.push_expression(&assignment.value, self_name);
        }
    }

    /// Finishes the text: tokenises it and reads the facts. The text is not trimmed, so the pieces keep their offsets.
    pub(crate) fn finish(
        self,
        selector: Option<&str>,
    ) -> (String, Vec<SqlPiece>, SqlTokens, SqlFacts) {
        let (tokens, facts) = analyse_for(&self.text, SqlDialect::from_selector(selector));
        (self.text, self.pieces, tokens, facts)
    }
}

/// `true` when `value`, assigned to `variable` (upper case), starts with the variable itself: `X = X + "..."` continues
/// the text instead of setting it afresh.
pub(crate) fn continues(value: &AnyL4gExpression, variable: &str) -> bool {
    let mut leaves = Vec::new();
    flatten_plus(value, &mut leaves);
    leaves
        .first()
        .and_then(variable_of)
        .is_some_and(|name| name == variable)
}

/// The leaves of an expression joined with `+`.
fn flatten_plus(expression: &AnyL4gExpression, out: &mut Vec<AnyL4gExpression>) {
    match expression {
        AnyL4gExpression::L4gBinaryExpression(b)
            if b.operator()
                .is_ok_and(|op| op.kind() == L4gSyntaxKind::PLUS) =>
        {
            if let (Ok(left), Ok(right)) = (b.left(), b.right()) {
                flatten_plus(&left, out);
                flatten_plus(&right, out);
                return;
            }
            out.push(expression.clone());
        }
        AnyL4gExpression::L4gParenthesizedExpression(p) => match p.expression() {
            Ok(inner) => flatten_plus(&inner, out),
            Err(_) => out.push(expression.clone()),
        },
        _ => out.push(expression.clone()),
    }
}

/// The identifiers a node reads: every name reference and the field name of every bracket reference, upper case.
///
/// Field names are included because the taint model follows identifiers: a credential held in
/// a table field is a credential when it is copied to a variable.
pub(crate) fn names_in_node(node: &biome_l4g_syntax::L4gSyntaxNode) -> Vec<String> {
    use biome_l4g_syntax::{L4gFieldReference, L4gNameReference};
    let mut out = Vec::new();
    for node in node.descendants() {
        if let Some(n) = L4gNameReference::cast_ref(&node) {
            if let Ok(token) = n.value_token() {
                out.push(normalize_name(token.text_trimmed()));
            }
        } else if let Some(f) = L4gFieldReference::cast_ref(&node)
            && let Some(name) = f.field_name()
        {
            out.push(name);
        }
    }
    out
}

/// The identifiers an expression reads. See [`names_in_node`].
pub(crate) fn names_in(expression: &AnyL4gExpression) -> Vec<String> {
    names_in_node(expression.syntax())
}

/// The variable an expression names: `SQLTEXT`, `[L]SQLTEXT` or `SQLTEXT(1..N)`. Upper case.
pub(crate) fn variable_of(expression: &AnyL4gExpression) -> Option<String> {
    match expression {
        AnyL4gExpression::L4gNameReference(n) => {
            Some(normalize_name(n.value_token().ok()?.text_trimmed()))
        }
        AnyL4gExpression::L4gFieldReference(f) if f.class_kind() == Some(L4gClassKind::Scope) => {
            f.field_name()
        }
        AnyL4gExpression::L4gCallExpression(c) => variable_of(&c.callee().ok()?),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_placeholder_is_padded() {
        let mut a = Assembly::default();
        a.push_placeholder(vec!["X".into()], TextRange::default());
        assert_eq!(a.text, " QQPH ");
    }
}
