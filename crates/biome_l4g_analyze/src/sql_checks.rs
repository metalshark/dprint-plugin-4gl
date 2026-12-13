//! Questions a SQL rule asks of a tokenized statement.
//!
//! Every check reads the tokens of [`biome_l4g_semantic::sql`], never the characters, so a keyword inside a string or a
//! comment is not a keyword. The checks are not a SQL parser: a subquery is a parenthesis that opens on `SELECT`, a column
//! is the word before an operator, a table is the name after `FROM`, `JOIN`, `UPDATE` or `INTO`. Each function says what
//! it reads.

use biome_l4g_semantic::sql::{SqlToken, SqlTokenKind, SqlTokens};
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

/// Keywords that can follow a table name in a `FROM` or `JOIN`, and so are not its alias.
const AFTER_TABLE_KEYWORDS: &[&str] = &[
    "WHERE", "ON", "JOIN", "INNER", "LEFT", "RIGHT", "FULL", "CROSS", "OUTER", "GROUP", "ORDER",
    "HAVING", "UNION", "WITH",
];

/// The significant tokens of a statement (comments left out) with the text they index.
pub(crate) struct SqlView<'a> {
    text: &'a str,
    toks: &'a [SqlToken],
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
    pub(crate) fn new(text: &'a str, toks: &'a [SqlToken]) -> Self {
        Self { text, toks }
    }

    fn kind(&self, i: usize) -> Option<SqlTokenKind> {
        self.toks.get(i).map(|t| t.kind)
    }

    fn text_at(&self, i: usize) -> &'a str {
        self.toks.get(i).map_or("", |t| t.text(self.text))
    }

    fn is_word(&self, i: usize, word: &str) -> bool {
        self.kind(i) == Some(SqlTokenKind::Word) && self.text_at(i).eq_ignore_ascii_case(word)
    }

    fn is_punct(&self, i: usize, punct: &str) -> bool {
        self.kind(i) == Some(SqlTokenKind::Punct) && self.text_at(i) == punct
    }

    /// `true` when token `i + 1` starts where token `i` ends.
    fn touches_next(&self, i: usize) -> bool {
        match (self.toks.get(i), self.toks.get(i + 1)) {
            (Some(a), Some(b)) => a.range.end == b.range.start,
            _ => false,
        }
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
    fn statements(&self) -> impl Iterator<Item = Self> + '_ {
        self.toks
            .split(|t| t.depth == 0 && t.kind == SqlTokenKind::Punct && t.text(self.text) == ";")
            .filter(|tokens| !tokens.is_empty())
            .map(|tokens| Self::new(self.text, tokens))
    }

    fn branches(self) -> impl Iterator<Item = Self> {
        self.toks
            .split(move |t| {
                t.depth == 0
                    && t.kind == SqlTokenKind::Word
                    && t.text(self.text).eq_ignore_ascii_case("UNION")
            })
            .map(move |tokens| {
                let branch = Self::new(self.text, tokens);
                if branch.first_is(&["ALL", "DISTINCT"]) {
                    Self::new(self.text, &tokens[1..])
                } else {
                    branch
                }
            })
    }

    fn outer(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.toks.len()).filter(|&i| self.toks[i].depth == 0)
    }

    /// The token after a numeric TOP clause, with or without parentheses.
    fn after_top(&self, i: usize) -> Option<usize> {
        if !self.is_word(i, "TOP") {
            return None;
        }
        if self.kind(i + 1) == Some(SqlTokenKind::Number) {
            return Some(i + 2);
        }
        (self.is_punct(i + 1, "(")
            && self.kind(i + 2) == Some(SqlTokenKind::Number)
            && self.is_punct(i + 3, ")"))
        .then_some(i + 4)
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
        self.statements().any(|s| {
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
            && !(self.kind(i) == Some(SqlTokenKind::Word) && self.text_at(i).starts_with('@'))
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
            range.clone().any(|i| {
                if !self.is_punct(i + 1, "(")
                    || !COLUMN_FUNCTIONS.iter().any(|f| self.is_word(i, f))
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

    /// `LIKE` followed by a string that starts with `%`.
    pub(crate) fn leading_like_wildcard(&self) -> bool {
        (0..self.toks.len()).any(|i| {
            self.is_word(i, "LIKE")
                && self.kind(i + 1) == Some(SqlTokenKind::String)
                && self.text_at(i + 1).starts_with("'%")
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
        let text = self.text_at(i);
        match self.kind(i) {
            Some(SqlTokenKind::BracketIdent) => {
                text.strip_prefix('[').and_then(|s| s.strip_suffix(']'))
            }
            Some(SqlTokenKind::QuotedIdent) => {
                text.strip_prefix('"').and_then(|s| s.strip_suffix('"'))
            }
            _ => None,
        }
        .unwrap_or(text)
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

    pub(crate) fn order_by_without_limit(&self) -> bool {
        self.statements().any(|s| {
            let mut ordered = false;
            // OFFSET/FETCH applies to the result, TOP only to one SELECT.
            let mut unlimited = false;
            for branch in s.branches() {
                let mut top = false;
                for i in branch.outer() {
                    if branch.is_word(i, "OFFSET")
                        || (branch.is_word(i, "FETCH") && branch.is_word(i + 1, "NEXT"))
                    {
                        return false;
                    }
                    top |= branch.after_top(i).is_some();
                    ordered |= branch.is_word(i, "ORDER") && branch.is_word(i + 1, "BY");
                }
                unlimited |= !top;
            }
            ordered && unlimited
        })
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

    /// A `SELECT` with no `TOP n` and no `WHERE`.
    pub(crate) fn open_ended_read(&self) -> bool {
        self.statements().flat_map(Self::branches).any(|s| {
            s.is_word(0, "SELECT")
                && !s
                    .outer()
                    .any(|i| s.after_top(i).is_some() || s.is_word(i, "WHERE"))
        })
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

    /// The first alias a subquery uses that it neither declares nor names as a table, upper case.
    ///
    /// A subquery is a `(` followed by `SELECT`; its extent runs to the matching `)`. An alias is the word that follows a
    /// table name after `FROM` or `JOIN`, with or without `AS`, unless it is a keyword that can follow a table
    /// (`FROM t WHERE` declares no alias). Every part of a dotted table name counts as a table.
    pub(crate) fn correlated_alias(&self) -> Option<String> {
        let n = self.toks.len();
        for open in 0..n {
            let Some(close) = self.subquery_end(open) else {
                continue;
            };
            let mut defined: Vec<String> = Vec::new();
            let mut tables: Vec<String> = Vec::new();
            for i in open..close {
                if !(self.is_word(i, "FROM") || self.is_word(i, "JOIN")) {
                    continue;
                }
                // The table name: a run of touching parts and dots. Every part counts as seen, so the schema of
                // `dbo.TBL` is not read as an outer alias.
                let mut at = i + 1;
                if !self.is_name_part(at) {
                    continue;
                }
                tables.push(self.part_name(at));
                while at + 2 < close
                    && self.is_punct(at + 1, ".")
                    && self.touches_next(at)
                    && self.touches_next(at + 1)
                    && self.is_name_part(at + 2)
                {
                    at += 2;
                    tables.push(self.part_name(at));
                }
                let mut alias_at = at + 1;
                if self.is_word(alias_at, "AS") {
                    alias_at += 1;
                }
                if alias_at < close
                    && self.kind(alias_at) == Some(SqlTokenKind::Word)
                    && !AFTER_TABLE_KEYWORDS
                        .iter()
                        .any(|k| self.is_word(alias_at, k))
                {
                    defined.push(self.text_at(alias_at).to_ascii_uppercase());
                }
            }
            let mut i = open;
            while i + 2 < close {
                let word_like = |k: usize| {
                    matches!(
                        self.kind(k),
                        Some(SqlTokenKind::Word | SqlTokenKind::Placeholder)
                    )
                };
                if word_like(i)
                    && self.is_punct(i + 1, ".")
                    && self.touches_next(i)
                    && self.touches_next(i + 1)
                    && word_like(i + 2)
                {
                    let alias = self.text_at(i).to_ascii_uppercase();
                    if !defined.contains(&alias) && !tables.contains(&alias) {
                        return Some(alias);
                    }
                    i += 3;
                } else {
                    i += 1;
                }
            }
        }
        None
    }

    fn part_name(&self, i: usize) -> String {
        self.identifier(i).to_ascii_uppercase()
    }

    /// A statement that starts with `INSERT INTO`, `UPDATE`, `DELETE FROM` or `DELETE` and the table it names.
    ///
    /// A table named by a placeholder is not a table name and is not reported.
    pub(crate) fn direct_write(&self) -> Option<DirectWrite> {
        let at = if self.is_word(0, "INSERT") && self.is_word(1, "INTO") {
            2
        } else if self.is_word(0, "UPDATE") {
            1
        } else if self.is_word(0, "DELETE") {
            if self.is_word(1, "FROM") { 2 } else { 1 }
        } else {
            return None;
        };
        if !self.is_name_part(at) {
            return None;
        }
        let mut last = at;
        while last + 2 < self.toks.len()
            && self.is_punct(last + 1, ".")
            && self.is_name_part(last + 2)
        {
            last += 2;
        }
        if self.kind(last) == Some(SqlTokenKind::Placeholder) {
            return None;
        }
        let audit_referenced = self.toks.iter().any(|t| {
            let word = t.text(self.text).to_ascii_uppercase();
            t.kind == SqlTokenKind::Word
                && ["UPDDATTIM", "UPDUSR", "UPDTICK"]
                    .iter()
                    .any(|a| word.contains(a))
        });
        Some(DirectWrite {
            table: self.part_name(last),
            audit_referenced,
        })
    }

    /// The first of `names` used as a schema or folder name: a name followed by `.`, a bracketed or quoted name, or a bare
    /// word. Compared without regard to case.
    pub(crate) fn names_used(&self, names: &[&str]) -> Option<String> {
        for (i, t) in self.toks.iter().enumerate() {
            let named = match t.kind {
                SqlTokenKind::Word | SqlTokenKind::BracketIdent | SqlTokenKind::QuotedIdent => {
                    let part = self.part_name(i);
                    names.iter().find(|n| n.eq_ignore_ascii_case(&part))
                }
                _ => None,
            };
            if let Some(name) = named {
                return Some((*name).to_ascii_uppercase());
            }
        }
        None
    }

    /// `X3.name`: the vendor's default schema written in front of a table.
    pub(crate) fn default_schema_prefix(&self) -> bool {
        (0..self.toks.len()).any(|i| {
            self.is_word(i, "X3")
                && self.is_punct(i + 1, ".")
                && self.touches_next(i)
                && self.touches_next(i + 1)
                && matches!(
                    self.kind(i + 2),
                    Some(
                        SqlTokenKind::Word | SqlTokenKind::BracketIdent | SqlTokenKind::Placeholder
                    )
                )
        })
    }

    /// T-SQL features another database may lack: `TOP n`, `GETDATE(`, `ISNULL(`, `NOLOCK`, `SCOPE_IDENTITY`,
    /// `TRY_CONVERT`, `IIF(`, a bracketed name, a `#` temporary table.
    pub(crate) fn server_only_syntax(&self) -> bool {
        if (0..self.toks.len()).any(|i| self.after_top(i).is_some()) {
            return true;
        }
        (0..self.toks.len()).any(|i| match self.kind(i) {
            Some(SqlTokenKind::BracketIdent) => {
                let inner = self
                    .text_at(i)
                    .trim_start_matches('[')
                    .trim_end_matches(']');
                !inner.is_empty() && inner.chars().all(|c| c.is_alphanumeric() || c == '_')
            }
            Some(SqlTokenKind::Word) => {
                let word = self.text_at(i).to_ascii_uppercase();
                word.starts_with('#') && word.len() > 1
                    || word.contains("NOLOCK")
                    || word.starts_with("SCOPE_IDENTITY")
                    || word.starts_with("TRY_CONVERT")
                    || ((word == "GETDATE" || word == "ISNULL" || word == "IIF")
                        && self.is_punct(i + 1, "("))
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
        let view = SqlView::new(sql, &code);
        f(&view, &tokens)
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
                false,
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
            v.direct_write()
        });
        assert_eq!(w.map(|w| w.table), Some("SORDER".to_string()));
        assert_eq!(
            check("update QQPH set a = 1", |v, _| v.direct_write()),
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
