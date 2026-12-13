//! Questions a SQL rule asks of a tokenized statement.
//!
//! Every check reads the tokens of [`biome_l4g_semantic::sql`], never the characters, so a keyword inside a string or a
//! comment is not a keyword. The checks are not a SQL parser: a subquery is a parenthesis that opens on `SELECT`, a column
//! is the word before an operator, a table is the name after `FROM`, `JOIN`, `UPDATE` or `INTO`. Each function says what
//! it reads.

use biome_l4g_semantic::sql::{self, SqlDialect, SqlToken, SqlTokenKind, SqlTokens};
use biome_string_case::StrLikeExtension;
use rustc_hash::FxHashSet;
use std::ops::Range;

/// Functions that stop an index being used when they wrap a column.
const COLUMN_FUNCTIONS: &[&str] = &[
    "UPPER",
    "LOWER",
    "YEAR",
    "MONTH",
    "DAY",
    "CONVERT",
    "CAST",
    "ISNULL",
    "COALESCE",
    "LEFT",
    "RIGHT",
    "SUBSTRING",
    "LTRIM",
    "RTRIM",
    "DATEPART",
    "DATEADD",
];

const ORACLE_COLUMN_FUNCTIONS: &[&str] = &[
    "TRUNC",
    "NVL",
    "NVL2",
    "TO_CHAR",
    "TO_DATE",
    "TO_NUMBER",
    "SUBSTR",
    "INSTR",
    "LENGTH",
];

/// Keywords that can follow a table name in a `FROM` or `JOIN`, and so are not its alias.
const AFTER_TABLE_KEYWORDS: &[&str] = &[
    "WHERE", "ON", "JOIN", "INNER", "LEFT", "RIGHT", "FULL", "CROSS", "OUTER", "GROUP", "ORDER",
    "HAVING", "UNION", "WITH",
];

/// The significant tokens of a statement (comments left out) with the text they index.
#[derive(Clone, Copy)]
pub(crate) struct SqlView<'a> {
    text: &'a str,
    toks: &'a [SqlToken],
    dialect: SqlDialect,
}

/// What the `Unassembled` check found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unassembled {
    /// The text is empty: the variable is never assigned, or it is a parameter.
    Empty,
    /// Only placeholders and punctuation: no SQL word was recovered.
    NoWords,
    /// A string, comment or bracketed name is open, or the parentheses do not balance.
    Unbalanced,
}

/// A direct write to a table, as read by [`SqlView::direct_write`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DirectWrite {
    /// The last part of the table name, upper case, brackets removed.
    pub table: String,
    /// `true` when the statement mentions an audit column.
    pub audit_referenced: bool,
}

impl<'a> SqlView<'a> {
    pub(crate) fn new(text: &'a str, toks: &'a [SqlToken], dialect: SqlDialect) -> Self {
        Self {
            text,
            toks,
            dialect,
        }
    }

    fn kind(&self, i: usize) -> Option<SqlTokenKind> {
        self.toks.get(i).map(|t| t.kind)
    }

    fn text_at(&self, i: usize) -> &'a str {
        self.toks.get(i).map_or("", |t| t.text(self.text))
    }

    fn is_word(&self, i: usize, word: &str) -> bool {
        sql::word_is(self.toks, self.text, i, word)
    }

    fn is_punct(&self, i: usize, punct: &str) -> bool {
        sql::punct(self.toks, self.text, i, punct)
    }

    fn any_word(&self, word: &str) -> bool {
        (0..self.toks.len()).any(|i| self.is_word(i, word))
    }

    fn first_is(&self, words: &[&str]) -> bool {
        words.iter().any(|w| self.is_word(0, w))
    }

    fn is_name_part(&self, i: usize) -> bool {
        matches!(
            self.kind(i),
            Some(
                SqlTokenKind::Word
                    | SqlTokenKind::Placeholder
                    | SqlTokenKind::BracketIdent
                    | SqlTokenKind::QuotedIdent
            )
        )
    }

    /// A single assembled string may hold multiple statements.
    fn statements(self) -> impl Iterator<Item = Self> {
        sql::statements(self.text, self.toks).map(move |s| Self {
            toks: sql::main_query(self.text, s),
            ..self
        })
    }

    fn branches(self) -> impl Iterator<Item = Self> {
        self.toks
            .split(move |t| {
                t.depth == 0
                    && t.kind == SqlTokenKind::Word
                    && t.text(self.text).eq_ignore_ascii_case("UNION")
            })
            .map(move |tokens| {
                let branch = Self {
                    toks: tokens,
                    ..self
                };
                if branch.first_is(&["ALL", "DISTINCT"]) {
                    Self {
                        toks: &tokens[1..],
                        ..self
                    }
                } else {
                    branch
                }
            })
    }

    fn outer(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.toks.len()).filter(|&i| self.toks[i].depth == 0)
    }

    fn after_top(&self, i: usize) -> Option<usize> {
        sql::after_top(self.toks, self.text, i)
    }

    fn select_top(&self, i: usize) -> Option<usize> {
        if !self.is_word(i, "SELECT") {
            return None;
        }
        let at = i + 1 + usize::from(self.is_word(i + 1, "DISTINCT") || self.is_word(i + 1, "ALL"));
        self.after_top(at)
    }

    /// The statement is empty, holds no SQL word, or the tokeniser could not balance it.
    pub(crate) fn unassembled(&self, tokens: &SqlTokens) -> Option<Unassembled> {
        if self.text.trim().is_empty() {
            return Some(Unassembled::Empty);
        }
        if !tokens.balanced {
            return Some(Unassembled::Unbalanced);
        }
        let has_word = self
            .toks
            .iter()
            .any(|t| matches!(t.kind, SqlTokenKind::Word));
        (!has_word).then_some(Unassembled::NoWords)
    }

    /// A placeholder where a table name goes: after `FROM`, `JOIN`, `UPDATE` or `INTO`.
    pub(crate) fn dynamic_table_name(&self) -> bool {
        (0..self.toks.len()).any(|i| {
            ["FROM", "JOIN", "UPDATE", "INTO"]
                .iter()
                .any(|w| self.is_word(i, w))
                && self.kind(i + 1) == Some(SqlTokenKind::Placeholder)
        })
    }

    /// `EXEC`, `EXECUTE` or `SP_EXECUTESQL` as a word.
    pub(crate) fn dynamic_execution(&self) -> bool {
        ["EXEC", "EXECUTE", "SP_EXECUTESQL"]
            .iter()
            .any(|w| self.any_word(w))
    }

    /// A three-part name (`a.b.c`), a `SYS.` name, `INFORMATION_SCHEMA` or `MASTER.DBO`.
    pub(crate) fn catalog_or_cross_database(&self) -> bool {
        let n = self.toks.len();
        for i in 0..n {
            if self.is_name_part(i)
                && self.is_punct(i + 1, ".")
                && self.is_name_part(i + 2)
                && self.is_punct(i + 3, ".")
                && self.is_name_part(i + 4)
            {
                return true;
            }
            if self.is_word(i, "SYS") && self.is_punct(i + 1, ".") {
                return true;
            }
            if self.is_word(i, "INFORMATION_SCHEMA") {
                return true;
            }
            if self.is_word(i, "MASTER") && self.is_punct(i + 1, ".") && self.is_word(i + 2, "DBO")
            {
                return true;
            }
        }
        false
    }

    pub(crate) fn update_or_delete_without_where(&self) -> bool {
        self.statements()
            .any(|s| s.first_is(&["UPDATE", "DELETE"]) && !s.outer().any(|i| s.is_word(i, "WHERE")))
    }

    /// Only the first equals sign of each SET item assigns. A subquery can
    /// contain comparisons and WHERE clauses without ending the SET list.
    pub(crate) fn equals_null(&self) -> bool {
        sql::statements(self.text, self.toks).any(|toks| {
            let s = Self { toks, ..*self };
            let mut in_set = false;
            let mut assigning = false;
            (0..s.toks.len()).any(|i| {
                if s.toks[i].depth == 0 {
                    if s.is_word(i, "SET") {
                        in_set = true;
                        assigning = true;
                    } else if s.is_word(i, "WHERE")
                        || s.is_word(i, "FROM")
                        || s.is_word(i, "OUTPUT")
                    {
                        in_set = false;
                        assigning = false;
                    } else if in_set && s.is_punct(i, ",") {
                        assigning = true;
                    } else if assigning && s.is_punct(i, "=") {
                        assigning = false;
                        return false;
                    }
                }
                s.is_punct(i, "=") && s.is_word(i + 1, "NULL")
            })
        })
    }

    pub(crate) fn select_star(&self) -> bool {
        (0..self.toks.len()).any(|i| {
            if !self.is_word(i, "SELECT") {
                return false;
            }
            let at =
                i + 1 + usize::from(self.is_word(i + 1, "DISTINCT") || self.is_word(i + 1, "ALL"));
            self.is_punct(self.after_top(at).unwrap_or(at), "*")
        })
    }

    /// Stop at the end of this query block, ignoring nested clause boundaries.
    fn where_ranges(&self) -> impl Iterator<Item = Range<usize>> + '_ {
        (0..self.toks.len())
            .filter(|&i| self.is_word(i, "WHERE"))
            .map(|i| {
                let depth = self.toks[i].depth;
                let start = i + 1;
                let end = (start..self.toks.len())
                    .find(|&j| {
                        let token = &self.toks[j];
                        if token.depth != depth {
                            return false;
                        }
                        match token.kind {
                            SqlTokenKind::Punct => matches!(token.text(self.text), ")" | ";"),
                            // The shortest clause terminators here are five bytes.
                            SqlTokenKind::Word if token.range.len() >= 5 => {
                                self.is_word(j, "UNION")
                                    || self.is_word(j, "HAVING")
                                    || ((self.is_word(j, "ORDER") || self.is_word(j, "GROUP"))
                                        && self.is_word(j + 1, "BY"))
                            }
                            _ => false,
                        }
                    })
                    .unwrap_or(self.toks.len());
                start..end
            })
    }

    fn is_column_start(&self, i: usize) -> bool {
        self.is_name_part(i)
            && !self.is_word(i, "NULL")
            && !(self.dialect != SqlDialect::SqlServer
                && (self.is_word(i, "SYSDATE") || self.is_word(i, "SYSTIMESTAMP")))
            && !(self.kind(i) == Some(SqlTokenKind::Word)
                && self.text_at(i).starts_with(['@', ':']))
    }

    fn column_end(&self, start: usize, end: usize) -> usize {
        let mut at = start + 1;
        while at + 1 < end && self.is_punct(at, ".") && self.is_name_part(at + 1) {
            at += 2;
        }
        at
    }

    pub(crate) fn function_on_column_in_where(&self) -> bool {
        self.where_ranges().any(|range| {
            self.query_indices(range.clone()).any(|i| {
                if !self.is_punct(i + 1, "(")
                    || !(COLUMN_FUNCTIONS.iter().any(|f| self.is_word(i, f))
                        || self.dialect != SqlDialect::SqlServer
                            && ORACLE_COLUMN_FUNCTIONS.iter().any(|f| self.is_word(i, f)))
                {
                    return false;
                }
                // Skip the type or date part, and DATEADD's interval. Commas
                // inside a type such as decimal(10,2) do not separate arguments.
                let skip = if self.is_word(i, "DATEADD") {
                    2
                } else if self.is_word(i, "CONVERT") || self.is_word(i, "DATEPART") {
                    1
                } else {
                    0
                };
                let mut start = i + 2;
                for _ in 0..skip {
                    let depth = self.toks[i + 1].depth + 1;
                    let Some(sep) = (start..range.end).find(|&j| {
                        self.toks[j].depth == depth
                            && (self.is_punct(j, ",") || self.is_punct(j, ")"))
                    }) else {
                        return false;
                    };
                    if self.is_punct(sep, ")") {
                        return false;
                    }
                    start = sep + 1;
                }
                if !self.is_column_start(start) {
                    return false;
                }
                let at = self.column_end(start, range.end);
                self.is_punct(at, ",")
                    || self.is_punct(at, ")")
                    || (self.is_word(i, "CAST") && self.is_word(at, "AS"))
            })
        })
    }

    pub(crate) fn leading_like_wildcard(&self) -> bool {
        (0..self.toks.len()).any(|i| {
            if !self.is_word(i, "LIKE") || self.kind(i + 1) != Some(SqlTokenKind::String) {
                return false;
            }
            let literal = self.text_at(i + 1).trim_start_matches(['n', 'N']);
            let Some((prefix, contents)) = literal.split_once('\'') else {
                return false;
            };
            let mut chars = contents.chars();
            if !prefix.is_empty() {
                chars.next();
            }
            matches!(chars.next(), Some('%' | '_'))
        })
    }

    /// Return a borrowed token range so qualified identifiers keep their parts.
    fn operand_before_operator(&self, range: Range<usize>) -> Option<Range<usize>> {
        let mut i = range.start;
        while i < range.end {
            if !self.is_column_start(i) {
                i = self.subquery_end(i).unwrap_or(i) + 1;
                continue;
            }
            let op = self.column_end(i, range.end);
            if op < range.end
                && (self.is_punct(op, "=")
                    || self.is_punct(op, "<")
                    || self.is_punct(op, ">")
                    || (self.is_punct(op, "!") && self.is_punct(op + 1, "="))
                    || self.is_word_operator(op)
                    || (self.is_word(op, "NOT") && self.is_word_operator(op + 1)))
            {
                return Some(i..op);
            }
            i = op;
        }
        None
    }

    fn same_column(&self, a: Range<usize>, b: Range<usize>) -> bool {
        if a.len() == 1 && b.len() == 1 {
            return self
                .identifier(a.start)
                .eq_ignore_ascii_case(self.identifier(b.start));
        }
        a.len() == b.len()
            && a.zip(b)
                .step_by(2)
                .all(|(i, j)| self.identifier(i).eq_ignore_ascii_case(self.identifier(j)))
    }

    fn identifier(&self, i: usize) -> &'a str {
        self.toks.get(i).map_or("", |t| t.identifier(self.text))
    }

    fn is_word_operator(&self, i: usize) -> bool {
        ["LIKE", "IN", "BETWEEN"].iter().any(|w| self.is_word(i, w))
    }

    /// Compare each operand with the first and stop at the first difference.
    pub(crate) fn or_across_columns(&self) -> bool {
        self.where_ranges().any(|range| {
            let depth = self.toks[range.start - 1].depth;
            let mut start = range.start;
            let mut first: Option<Range<usize>> = None;
            for i in range
                .clone()
                .filter(|&i| self.toks[i].depth == depth && self.is_word(i, "OR"))
                .chain([range.end])
            {
                if i == range.end && start == range.start {
                    break;
                }
                if let Some(column) = self.operand_before_operator(start..i) {
                    if let Some(previous) = &first {
                        if !self.same_column(previous.clone(), column) {
                            return true;
                        }
                    } else {
                        first = Some(column);
                    }
                }
                start = i + 1;
            }
            false
        })
    }

    // ROWNUM comparisons within grouped predicates count, but a nested
    // SELECT's ROWNUM cannot limit the outer result.
    fn rownum_bound(&self) -> bool {
        self.where_ranges().any(|range| {
            self.toks[range.start - 1].depth == 0
                && self.query_indices(range).any(|i| {
                    self.is_word(i, "ROWNUM")
                        && (self.is_punct(i + 1, "=")
                            || (self.is_punct(i + 1, "<") && !self.is_punct(i + 2, ">"))
                            || (i > 0 && self.is_punct(i - 1, ">"))
                            || (i > 1 && self.is_punct(i - 2, ">") && self.is_punct(i - 1, "=")))
                })
        })
    }

    // FETCH limits the compound result. TOP and ROWNUM apply to one branch.
    // OFFSET alone only skips rows.
    fn unbounded(&self, ordered_only: bool) -> bool {
        self.statements().any(|s| {
            let mut ordered = false;
            let mut unbounded = false;
            for branch in s.branches() {
                let mut bounded = false;
                let mut has_where = false;
                for i in branch.outer() {
                    if branch.is_word(i, "FETCH")
                        && (branch.is_word(i + 1, "FIRST") || branch.is_word(i + 1, "NEXT"))
                    {
                        return false;
                    }
                    if branch.is_word(i, "WHERE") {
                        has_where = true;
                    }
                    if branch.is_word(i, "ORDER") && branch.is_word(i + 1, "BY") {
                        ordered = true;
                    }
                    bounded |=
                        branch.dialect != SqlDialect::Oracle && branch.select_top(i).is_some();
                }
                if !bounded && has_where {
                    bounded = !ordered_only
                        || (branch.dialect != SqlDialect::SqlServer && branch.rownum_bound());
                }
                unbounded |= !bounded && (ordered_only || branch.is_word(0, "SELECT"));
            }
            unbounded && (!ordered_only || ordered)
        })
    }

    pub(crate) fn order_by_without_limit(&self) -> bool {
        self.unbounded(true)
    }

    /// `NOT IN (SELECT`.
    pub(crate) fn not_in_subquery(&self) -> bool {
        (0..self.toks.len()).any(|i| {
            self.is_word(i, "NOT")
                && self.is_word(i + 1, "IN")
                && self.is_punct(i + 2, "(")
                && self.is_word(i + 3, "SELECT")
        })
    }

    pub(crate) fn open_ended_read(&self) -> bool {
        self.unbounded(false)
    }

    fn subquery_end(&self, open: usize) -> Option<usize> {
        if !self.is_punct(open, "(") || !self.is_word(open + 1, "SELECT") {
            return None;
        }
        let depth = self.toks[open].depth + 1;
        Some(
            (open + 2..self.toks.len())
                .find(|&i| self.toks[i].depth == depth && self.is_punct(i, ")"))
                .unwrap_or(self.toks.len()),
        )
    }

    // Keep grouped expressions, but let each nested SELECT handle its own clauses.
    fn query_indices(&self, mut range: Range<usize>) -> impl Iterator<Item = usize> + '_ {
        std::iter::from_fn(move || {
            while let Some(i) = range.next() {
                if let Some(close) = self.subquery_end(i) {
                    range.start = close + 1;
                } else {
                    return Some(i);
                }
            }
            None
        })
    }

    /// The first qualifier a subquery neither declares nor names as a table.
    pub(crate) fn correlated_alias(&self) -> Option<String> {
        let mut local = FxHashSet::default();
        for open in 0..self.toks.len() {
            let Some(close) = self.subquery_end(open) else {
                continue;
            };
            local.clear();
            let body = open + 2..close;
            for i in self.query_indices(body.clone()) {
                if !(self.is_word(i, "FROM") || self.is_word(i, "JOIN"))
                    || !self.is_name_part(i + 1)
                {
                    continue;
                }
                let end = self.column_end(i + 1, close);
                for part in (i + 1..end).step_by(2) {
                    local.insert(self.identifier(part).to_ascii_lowercase_cow());
                }
                let alias = end + usize::from(self.is_word(end, "AS"));
                if alias < close
                    && self.is_name_part(alias)
                    && !AFTER_TABLE_KEYWORDS.iter().any(|k| self.is_word(alias, k))
                {
                    local.insert(self.identifier(alias).to_ascii_lowercase_cow());
                }
            }
            for i in self.query_indices(body) {
                if self.is_name_part(i)
                    && self.is_punct(i + 1, ".")
                    && self.is_name_part(i + 2)
                    && !self.is_punct(i - 1, ".")
                {
                    let alias = self.identifier(i);
                    if !local.contains(alias.to_ascii_lowercase_cow().as_ref()) {
                        return Some(alias.to_ascii_uppercase());
                    }
                }
            }
        }
        None
    }

    pub(crate) fn direct_writes(self) -> impl Iterator<Item = DirectWrite> {
        self.statements().filter_map(|s| s.direct_write())
    }

    fn direct_write(&self) -> Option<DirectWrite> {
        let target = sql::write_target(self.toks, self.text)?;
        let table = target.identifier(self.text);
        if target.kind == SqlTokenKind::Placeholder || table.starts_with(['#', '@']) {
            return None;
        }
        let audit_referenced = (0..self.toks.len()).any(|i| {
            if !self.is_name_part(i) {
                return false;
            }
            let name = self.identifier(i);
            ["UPDDATTIM", "UPDUSR", "UPDTICK"].iter().any(|a| {
                name.as_bytes()
                    .windows(a.len())
                    .any(|w| w.eq_ignore_ascii_case(a.as_bytes()))
            })
        });
        Some(DirectWrite {
            table: table.to_ascii_uppercase(),
            audit_referenced,
        })
    }

    /// A configured folder anywhere or the default schema before a table.
    pub(crate) fn hard_coded_schema(&self, names: &[Box<str>]) -> bool {
        (0..self.toks.len()).any(|i| {
            if !self.is_name_part(i) || self.kind(i) == Some(SqlTokenKind::Placeholder) {
                return false;
            }
            let name = self.identifier(i);
            (name.eq_ignore_ascii_case("X3")
                && self.is_punct(i + 1, ".")
                && self.is_name_part(i + 2))
                || names.iter().any(|n| name.eq_ignore_ascii_case(n))
        })
    }

    pub(crate) fn server_only_syntax(&self) -> bool {
        (0..self.toks.len()).any(|i| match self.kind(i) {
            Some(SqlTokenKind::BracketIdent) => true,
            Some(SqlTokenKind::Word) => {
                let word = self.text_at(i);
                (word.starts_with('#') && word.len() > 1)
                    || self.after_top(i).is_some()
                    || (self.is_word(i, "NOLOCK")
                        && i > 0
                        && (self.is_punct(i - 1, "(") || self.is_punct(i - 1, ",")))
                    || (self.is_punct(i + 1, "(")
                        && ["GETDATE", "ISNULL", "IIF", "SCOPE_IDENTITY", "TRY_CONVERT"]
                            .iter()
                            .any(|f| word.eq_ignore_ascii_case(f)))
            }
            _ => false,
        })
    }

    pub(crate) fn oracle_only_syntax(&self) -> bool {
        (0..self.toks.len()).any(|i| match self.kind(i) {
            Some(SqlTokenKind::String) => self
                .text_at(i)
                .trim_start_matches(['N', 'n'])
                .starts_with(['q', 'Q']),
            Some(SqlTokenKind::Word) => {
                self.is_word(i, "ROWNUM")
                    || self.is_word(i, "SYSDATE")
                    || (self.is_word(i, "CONNECT") && self.is_word(i + 1, "BY"))
                    || (self.is_punct(i + 1, "(")
                        && [
                            "NVL",
                            "NVL2",
                            "DECODE",
                            "TO_CHAR",
                            "TO_DATE",
                            "TO_NUMBER",
                            "TRUNC",
                            "SUBSTR",
                        ]
                        .iter()
                        .any(|f| self.is_word(i, f)))
            }
            _ => false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use biome_l4g_semantic::sql::tokenize;

    fn check<T>(sql: &str, f: impl Fn(&SqlView, &SqlTokens) -> T) -> T {
        let tokens = tokenize(sql);
        let code = tokens.significant();
        let view = SqlView::new(sql, &code, SqlDialect::Unknown);
        f(&view, &tokens)
    }

    #[test]
    fn token_matches_respect_kind_case_and_byte_offsets() {
        check("é SeLeCt [SELECT] 'select' , selection", |view, _| {
            assert!(view.is_word(1, "SELECT"));
            for i in [0, 2, 3, 4, 5, 6] {
                assert!(!view.is_word(i, "SELECT"));
            }
            assert!(view.is_punct(4, ","));
            assert!(!view.is_punct(6, ","));
        });
    }

    #[test]
    fn words_in_strings_and_comments_are_not_read() {
        assert!(!check(
            "select a from t where b = 'x or y' -- exec",
            |v, _| v.dynamic_execution()
        ));
        assert!(check("exec sp_who", |v, _| v.dynamic_execution()));
        assert!(!check("select 'x = null'", |v, _| v.equals_null()));
        assert!(check("select a from t where b = null", |v, _| v.equals_null()));
    }

    #[test]
    fn writes_require_their_own_outer_where() {
        for sql in [
            "update t set x = (select max(a) from u where b = 1)",
            "delete from t; select a from u where b = 1",
            "select 1 where 1=1; update t set x = 1",
        ] {
            assert!(
                check(sql, |v, _| v.update_or_delete_without_where()),
                "{sql}"
            );
        }
        assert!(!check(
            "update t set x=(select a from u) where b = 1",
            |v, _| v.update_or_delete_without_where()
        ));
    }

    #[test]
    fn assignments_and_comparisons_keep_their_scope() {
        assert!(!check(
            "update t set a=(select b from u where c=1), d=null where id=1",
            |v, _| v.equals_null()
        ));
        for sql in [
            "update t set a=(select b from u where c=null)",
            "update t set d=null; select * from u where b=null",
            "update t set a=case when b=null then 1 else 0 end",
        ] {
            assert!(check(sql, |v, _| v.equals_null()), "{sql}");
        }
    }

    #[test]
    fn limits_apply_to_the_outer_query() {
        for sql in [
            "select top (10) * from t order by a",
            "select top /* rows */ 10 * from t order by a",
        ] {
            check(sql, |v, _| {
                assert!(v.select_star());
                assert!(v.server_only_syntax());
                assert!(!v.order_by_without_limit());
                assert!(!v.open_ended_read());
            });
        }
        for sql in [
            "select a,(select top 1 b from u where id=1) from t order by a",
            "select a from t order by a; select top 1 b from u where id=1",
        ] {
            check(sql, |v, _| {
                assert!(v.open_ended_read());
                assert!(v.order_by_without_limit());
            });
        }
    }

    #[test]
    fn row_limits_respect_query_scope() {
        for (sql, needs_limit) in [
            ("select a from t where (rownum <= :n) order by a", false),
            ("select a from t where 10 >= rownum order by a", false),
            ("select a from t where rownum <> 3 order by a", true),
            (
                "select a from t where exists (select b from u where rownum=1) order by a",
                true,
            ),
            (
                "select a from t union all select a from u order by a fetch first 3 rows only",
                false,
            ),
            ("select top (@n + 1) * from t order by a", false),
        ] {
            assert_eq!(
                check(sql, |v, _| v.order_by_without_limit()),
                needs_limit,
                "{sql}"
            );
        }
        assert!(check(
            "with c as (select a from t where b=null) select a from c",
            |v, _| v.equals_null()
        ));
    }

    #[test]
    fn column_checks_understand_delimited_names_and_constants() {
        for (clause, expected) in [
            ("[A]=1 or [B]=2", true),
            ("[A]=1 or a=2", false),
            ("[t].[A]=1 or t.a=2", false),
            ("[t.A]=1 or t.A=2", true),
            ("a=1 or 2=2", false),
            ("a=1 or a=2; select b from t where b=1 or c=2", true),
        ] {
            assert_eq!(
                check(&format!("select a from t where {clause}"), |v, _| v
                    .or_across_columns()),
                expected,
                "{clause}"
            );
        }
        assert!(!check("select a from t where b=year(2025)", |v, _| v
            .function_on_column_in_where()));
        assert!(check("select a from t where b=year(t.[day])", |v, _| v
            .function_on_column_in_where()));
    }

    #[test]
    fn functions_check_the_column_argument() {
        for (expr, expected) in [
            ("CAST(b AS int)", true),
            ("CAST(2025 AS int)", false),
            ("CONVERT(decimal(10,2), [cost])", true),
            ("CONVERT(int, 1)", false),
            ("DATEPART(year, created)", true),
            ("DATEPART(year, '2025-01-01')", false),
            ("DATEADD(day, 1, created)", true),
            ("DATEADD(day, 1, NULL)", false),
        ] {
            assert_eq!(
                check(&format!("select a from t where {expr}=1"), |v, _| v
                    .function_on_column_in_where()),
                expected,
                "{expr}"
            );
        }
    }

    #[test]
    fn union_branches_do_not_share_filters_or_limits() {
        for sql in [
            "select a from t where b=1 union all select a from u",
            "select a from t union select top 2 a from u",
            "select top (1) a from t union all select a from u order by a",
        ] {
            assert!(check(sql, |v, _| v.open_ended_read()), "{sql}");
        }
        for (sql, expected) in [
            (
                "select top 1 a from t union all select a from u order by a",
                true,
            ),
            (
                "select a from t union select top 1 a from u order by a",
                true,
            ),
            (
                "select top 1 a from t union all select top 2 a from u order by a",
                false,
            ),
            (
                "select a from t union select a from u order by a offset 1 rows",
                true,
            ),
            (
                "select top 1 a from t where exists (select b from u union select c from v) order by a",
                false,
            ),
        ] {
            assert_eq!(
                check(sql, |v, _| v.order_by_without_limit()),
                expected,
                "{sql}"
            );
        }
        assert!(!check(
            "select a from t where a=1 union all select top 1 a from u",
            |v, _| v.open_ended_read()
        ));
    }

    #[test]
    fn nested_predicates_belong_to_their_own_query() {
        for (clause, expected) in [
            ("exists (select 1 from u where b=1) or a=1", false),
            ("a=1 or exists (select 1 from u where b=1)", false),
            ("exists (select 1 from u where b=1 or c=2) or a=1", true),
            ("exists (select 1 from u where b=1) and c=1 or a=1", true),
            ("(a=1) or (b=2)", true),
        ] {
            assert_eq!(
                check(&format!("select a from t where {clause}"), |v, _| v
                    .or_across_columns()),
                expected,
                "{clause}"
            );
        }
    }

    #[test]
    fn parameters_are_not_column_references() {
        for (expr, expected) in [
            ("YEAR(@p)", false),
            ("YEAR([@p])", true),
            ("YEAR(t.created)", true),
            ("DATEADD(day, 1, @start)", false),
        ] {
            assert_eq!(
                check(&format!("select a from t where {expr}=1"), |v, _| v
                    .function_on_column_in_where()),
                expected,
                "{expr}"
            );
        }
        assert!(!check("select a from t where a=1 or @p=1", |v, _| v
            .or_across_columns()));
    }

    #[test]
    fn select_star_with_top() {
        assert!(check("select top 5 * from t", |v, _| v.select_star()));
        assert!(!check("select count(*) from t", |v, _| v.select_star()));
    }

    #[test]
    fn or_across_columns_reads_the_column_before_the_operator() {
        assert!(check("select a from t where b = 1 or c = 2", |v, _| v
            .or_across_columns()));
        assert!(!check("select a from t where b = 1 or b = 2", |v, _| v
            .or_across_columns()));
        assert!(!check("select a from t where (b = 1 or c = 2)", |v, _| v
            .or_across_columns()));
        assert!(!check(
            "select a from t where b = 1 or b not in (2, 3)",
            |v, _| v.or_across_columns()
        ));
    }

    #[test]
    fn functions_belong_to_their_own_where_clause() {
        for (predicate, expected) in [
            ("a in (select year(b) from u)", false),
            (
                "exists (select 1 from u order by year(b) offset 0 rows)",
                false,
            ),
            ("a in (select year(b) from u where month(c)=1)", true),
            ("(a in (select b from u) or year(c)=1)", true),
        ] {
            let sql = format!("select a from t where {predicate}");
            assert_eq!(
                check(&sql, |v, _| v.function_on_column_in_where()),
                expected,
                "{sql}"
            );
        }
    }

    #[test]
    fn delimited_schema_and_alias_names() {
        for table in ["[X3].[t]", "x3 . t", r#""X3" /* gap */ . "t""#] {
            assert!(
                check(&format!("select a from {table}"), |v, _| v
                    .hard_coded_schema(&[])),
                "{table}"
            );
        }
        assert!(!check("select 'X3.t' from [X3.t]", |v, _| v.hard_coded_schema(&[])));
        for (predicate, expected) in [
            ("i.b=[o].[b]", true),
            ("i.b=o . b", true),
            (r#"i.b="O"."b""#, true),
            ("i.b=1", false),
            ("[i].[b]=1", false),
        ] {
            let sql = format!(
                "select o.a from t o where exists (select 1 from [dbo] . [u] as [i] where {predicate})"
            );
            assert_eq!(
                check(&sql, |v, _| v.correlated_alias().is_some()),
                expected,
                "{sql}"
            );
        }
    }

    #[test]
    fn audit_columns_belong_to_one_write() {
        for (sql, expected) in [
            ("update t set a=1; select UPDUSR from u", false),
            ("update t set [UPDUSR]=1", true),
            ("update t set UPDDATTIM_0=1", true),
            ("update t set a='UPDUSR'", false),
        ] {
            assert_eq!(
                check(sql, |v, _| v
                    .direct_writes()
                    .next()
                    .unwrap()
                    .audit_referenced),
                expected,
                "{sql}"
            );
        }
    }

    #[test]
    fn correlated_alias_is_the_outer_alias() {
        let sql = "select a from t where exists (select 1 from u where u.b = t.b)";
        assert_eq!(
            check(sql, |v, _| v.correlated_alias()),
            Some("T".to_string())
        );
        let sql = "select a from t where b in (select u.b from u)";
        assert_eq!(check(sql, |v, _| v.correlated_alias()), None);
    }

    #[test]
    fn direct_write_skips_custom_and_dynamic_tables() {
        let w = check("update SORDER set a = 1 where b = 2", |v, _| {
            v.direct_writes().next()
        });
        assert_eq!(w.map(|w| w.table), Some("SORDER".to_string()));
        assert_eq!(
            check("update QQPH set a = 1", |v, _| v.direct_writes().next()),
            None
        );
    }

    #[test]
    fn unassembled_cases() {
        assert_eq!(check("", |v, t| v.unassembled(t)), Some(Unassembled::Empty));
        assert_eq!(
            check("select a from (b", |v, t| v.unassembled(t)),
            Some(Unassembled::Unbalanced)
        );
        assert_eq!(
            check(" QQPH ", |v, t| v.unassembled(t)),
            Some(Unassembled::NoWords)
        );
        assert_eq!(check("select a from b", |v, t| v.unassembled(t)), None);
    }

    #[test]
    fn server_only_syntax_cases() {
        assert!(check("select top 5 a from t with (nolock)", |v, _| v
            .server_only_syntax()));
        assert!(check("select [a] from t", |v, _| v.server_only_syntax()));
        assert!(!check("select a from t where b = 1", |v, _| v.server_only_syntax()));
    }
}
