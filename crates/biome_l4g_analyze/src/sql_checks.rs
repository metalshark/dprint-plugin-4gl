//! Questions a SQL rule asks of a tokenized statement.
//!
//! Every check reads the tokens of [`biome_l4g_semantic::sql`], never the characters, so a keyword inside a string or a
//! comment is not a keyword. The checks are not a SQL parser: a subquery is a parenthesis that opens on `SELECT`, a column
//! is the word before an operator, a table is the name after `FROM`, `JOIN`, `UPDATE` or `INTO`. Each function says what
//! it reads.

use biome_l4g_semantic::sql::{SqlToken, SqlTokenKind, SqlTokens};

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
    toks: Vec<&'a SqlToken>,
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
    pub(crate) fn new(text: &'a str, tokens: &'a SqlTokens) -> Self {
        Self {
            text,
            toks: tokens
                .tokens
                .iter()
                .filter(|t| t.kind != SqlTokenKind::Comment)
                .collect(),
        }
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

    /// `TOP` followed by a number.
    fn has_top_number(&self) -> bool {
        (0..self.toks.len())
            .any(|i| self.is_word(i, "TOP") && self.kind(i + 1) == Some(SqlTokenKind::Number))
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

    /// The statement starts with `UPDATE` or `DELETE` and has no `WHERE`.
    pub(crate) fn update_or_delete_without_where(&self) -> bool {
        self.first_is(&["UPDATE", "DELETE"]) && !self.any_word("WHERE")
    }

    /// `= NULL` (also `<= NULL` and `>= NULL`: the `=` token is followed by `NULL`), outside the `SET` list of an
    /// `UPDATE`, where `C = NULL` assigns.
    pub(crate) fn equals_null(&self) -> bool {
        let mut in_set = false;
        (0..self.toks.len()).any(|i| {
            if self.is_word(i, "SET") {
                in_set = true;
            } else if self.is_word(i, "WHERE") {
                in_set = false;
            }
            !in_set && self.is_punct(i, "=") && self.is_word(i + 1, "NULL")
        })
    }

    /// `SELECT *` or `SELECT TOP n *`.
    pub(crate) fn select_star(&self) -> bool {
        (0..self.toks.len()).any(|i| {
            if !self.is_word(i, "SELECT") {
                return false;
            }
            let mut at = i + 1;
            if self.is_word(at, "TOP") && self.kind(at + 1) == Some(SqlTokenKind::Number) {
                at += 2;
            }
            self.is_punct(at, "*")
        })
    }

    /// The token range of the first `WHERE` clause: after the word, up to the first `ORDER BY` or `GROUP BY` after it.
    fn where_range(&self) -> Option<std::ops::Range<usize>> {
        let start = (0..self.toks.len()).find(|i| self.is_word(*i, "WHERE"))? + 1;
        let end = (start..self.toks.len())
            .find(|i| {
                (self.is_word(*i, "ORDER") || self.is_word(*i, "GROUP"))
                    && self.is_word(i + 1, "BY")
            })
            .unwrap_or(self.toks.len());
        Some(start..end)
    }

    /// A function from `COLUMN_FUNCTIONS` applied to a single column in the `WHERE` clause.
    pub(crate) fn function_on_column_in_where(&self) -> bool {
        let Some(range) = self.where_range() else {
            return false;
        };
        range.clone().any(|i| {
            if !COLUMN_FUNCTIONS.iter().any(|f| self.is_word(i, f)) || !self.is_punct(i + 1, "(") {
                return false;
            }
            // One column: words, numbers, brackets and dots, then `,` or `)`.
            let mut at = i + 2;
            let first = at;
            while at < range.end
                && (matches!(
                    self.kind(at),
                    Some(
                        SqlTokenKind::Word
                            | SqlTokenKind::Placeholder
                            | SqlTokenKind::Number
                            | SqlTokenKind::BracketIdent
                    )
                ) || self.is_punct(at, "."))
            {
                at += 1;
            }
            at > first && (self.is_punct(at, ",") || self.is_punct(at, ")"))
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

    /// The column an operator in `tokens` is applied to, upper case; empty when there is none.
    ///
    /// The column is the first run of words and dots that an operator follows; `NOT IN`, `NOT LIKE` and `NOT BETWEEN`
    /// are operators too.
    fn operand_before_operator(&self, range: std::ops::Range<usize>) -> String {
        let mut i = range.start;
        while i < range.end {
            if !matches!(
                self.kind(i),
                Some(SqlTokenKind::Word | SqlTokenKind::Placeholder | SqlTokenKind::Number)
            ) {
                i += 1;
                continue;
            }
            let start = i;
            let mut end = i + 1;
            while end + 1 < range.end
                && self.is_punct(end, ".")
                && self.toks[end - 1].range.end == self.toks[end].range.start
                && self.toks[end].range.end == self.toks[end + 1].range.start
                && matches!(
                    self.kind(end + 1),
                    Some(SqlTokenKind::Word | SqlTokenKind::Placeholder | SqlTokenKind::Number)
                )
            {
                end += 2;
            }
            let op = end;
            let is_operator = op < range.end
                && (self.is_punct(op, "=")
                    || self.is_punct(op, "<")
                    || self.is_punct(op, ">")
                    || (self.is_punct(op, "!") && self.is_punct(op + 1, "="))
                    || self.is_word_operator(op)
                    || (self.is_word(op, "NOT") && self.is_word_operator(op + 1)));
            if is_operator {
                let mut name = String::new();
                for t in &self.toks[start..end] {
                    name.push_str(t.text(self.text));
                }
                return name.to_ascii_uppercase();
            }
            i = end;
        }
        String::new()
    }

    fn is_word_operator(&self, i: usize) -> bool {
        ["LIKE", "IN", "BETWEEN"].iter().any(|w| self.is_word(i, w))
    }

    /// An `OR` between conditions on different columns in the `WHERE` clause.
    pub(crate) fn or_across_columns(&self) -> bool {
        let Some(range) = self.where_range() else {
            return false;
        };
        // Split at `OR` outside parentheses. The depth starts at zero at the start of the clause and never goes below it.
        let mut parts: Vec<std::ops::Range<usize>> = Vec::new();
        let mut depth = 0u32;
        let mut last = range.start;
        for i in range.clone() {
            if self.is_punct(i, "(") {
                depth += 1;
            } else if self.is_punct(i, ")") {
                depth = depth.saturating_sub(1);
            } else if depth == 0 && self.is_word(i, "OR") {
                parts.push(last..i);
                last = i + 1;
            }
        }
        parts.push(last..range.end);
        if parts.len() < 2 {
            return false;
        }
        let mut columns: Vec<String> = Vec::new();
        for part in parts {
            let column = self.operand_before_operator(part);
            if !columns.contains(&column) {
                columns.push(column);
            }
        }
        columns.len() > 1
    }

    /// `ORDER BY` with no `TOP n`, `FETCH NEXT` or `OFFSET`.
    pub(crate) fn order_by_without_limit(&self) -> bool {
        let order_by =
            (0..self.toks.len()).any(|i| self.is_word(i, "ORDER") && self.is_word(i + 1, "BY"));
        let fetch =
            (0..self.toks.len()).any(|i| self.is_word(i, "FETCH") && self.is_word(i + 1, "NEXT"));
        order_by && !self.has_top_number() && !fetch && !self.any_word("OFFSET")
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
        self.first_is(&["SELECT"]) && !self.has_top_number() && !self.any_word("WHERE")
    }

    /// The first alias a subquery uses that it neither declares nor names as a table, upper case.
    ///
    /// A subquery is a `(` followed by `SELECT`; its extent runs to the matching `)`. An alias is the word that follows a
    /// table name after `FROM` or `JOIN`, with or without `AS`, unless it is a keyword that can follow a table
    /// (`FROM t WHERE` declares no alias). Every part of a dotted table name counts as a table.
    pub(crate) fn correlated_alias(&self) -> Option<String> {
        let n = self.toks.len();
        for open in 0..n {
            if !(self.is_punct(open, "(") && self.is_word(open + 1, "SELECT")) {
                continue;
            }
            let mut depth = 0i32;
            let mut close = n;
            for i in open..n {
                if self.is_punct(i, "(") {
                    depth += 1;
                } else if self.is_punct(i, ")") {
                    depth -= 1;
                    if depth == 0 {
                        close = i;
                        break;
                    }
                }
            }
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
        self.text_at(i)
            .trim_matches(|c| matches!(c, '[' | ']' | '"'))
            .to_ascii_uppercase()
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
        if self.has_top_number() {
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
        let view = SqlView::new(sql, &tokens);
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
