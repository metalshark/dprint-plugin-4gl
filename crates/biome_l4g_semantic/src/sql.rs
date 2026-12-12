//! A small T-SQL tokeniser and the facts read from it.
//!
//! A script builds SQL as a string from literal pieces and variables. The assembled text, with a placeholder for every
//! variable piece, is tokenized here: strings, comments, quoted identifiers, brackets and words are kept apart, so a rule
//! can look for keywords without matching inside a string. This is not a SQL parser. It does not build a tree; it gives
//! the parenthesis depth of each token and the tables a statement reads or writes. A text it cannot balance is
//! reported through [`SqlTokens::balanced`].

use std::ops::Range;

/// The text that stands for a variable piece in assembled SQL.
pub const PLACEHOLDER: &str = "QQPH";

/// The kinds of token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlTokenKind {
    /// A keyword or an unquoted identifier.
    Word,
    Number,
    /// `'text'`, with `''` for a quote.
    String,
    /// `"name"`.
    QuotedIdent,
    /// `[name]`.
    BracketIdent,
    /// `-- line` or `/* block */`.
    Comment,
    /// One punctuation or operator character.
    Punct,
    /// The placeholder for a variable piece.
    Placeholder,
}

/// A token with its byte range in the text and the parenthesis depth it sits at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqlToken {
    pub kind: SqlTokenKind,
    pub range: Range<usize>,
    /// The number of open parentheses before the token. A `(` has the depth outside it, a `)` the depth inside it.
    pub depth: u32,
}

impl SqlToken {
    /// The token text.
    pub fn text<'a>(&self, source: &'a str) -> &'a str {
        &source[self.range.clone()]
    }
}

/// The result of tokenising.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SqlTokens {
    pub tokens: Vec<SqlToken>,
    /// `false` when a string, comment or bracketed name is not closed, or the parentheses do not balance.
    pub balanced: bool,
}

impl SqlTokens {
    /// Borrow the original slice unless comments need to be removed.
    pub fn significant(&self) -> std::borrow::Cow<'_, [SqlToken]> {
        if self.tokens.iter().any(|t| t.kind == SqlTokenKind::Comment) {
            self.tokens
                .iter()
                .filter(|t| t.kind != SqlTokenKind::Comment)
                .cloned()
                .collect::<Vec<_>>()
                .into()
        } else {
            self.tokens.as_slice().into()
        }
    }
}

fn is_word_start(c: char) -> bool {
    c.is_alphabetic() || matches!(c, '_' | '@' | '#')
}

fn is_word_part(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '@' | '#' | '$')
}

/// Splits `text` into tokens.
pub fn tokenize(text: &str) -> SqlTokens {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut balanced = true;
    let mut depth: u32 = 0;
    let mut i = 0;
    while i < bytes.len() {
        let rest = &text[i..];
        let c = rest.chars().next().unwrap_or(' ');
        let start = i;
        if c.is_whitespace() {
            i += c.len_utf8();
            continue;
        }
        let (kind, end) = if rest.starts_with("--") {
            let end = rest.find('\n').map_or(text.len(), |n| i + n);
            (SqlTokenKind::Comment, end)
        } else if rest.starts_with("/*") {
            // T-SQL block comments nest.
            let mut level = 0usize;
            let mut j = i;
            let mut closed = false;
            while j < bytes.len() {
                if text[j..].starts_with("/*") {
                    level += 1;
                    j += 2;
                } else if text[j..].starts_with("*/") {
                    level -= 1;
                    j += 2;
                    if level == 0 {
                        closed = true;
                        break;
                    }
                } else {
                    j += text[j..].chars().next().map_or(1, char::len_utf8);
                }
            }
            balanced &= closed;
            (SqlTokenKind::Comment, j.min(text.len()))
        } else if c == '\'' {
            let (end, closed) = scan_quoted(text, i, '\'');
            balanced &= closed;
            (SqlTokenKind::String, end)
        } else if c == '"' {
            let (end, closed) = scan_quoted(text, i, '"');
            balanced &= closed;
            (SqlTokenKind::QuotedIdent, end)
        } else if c == '[' {
            let (end, closed) = scan_bracket(text, i);
            balanced &= closed;
            (SqlTokenKind::BracketIdent, end)
        } else if c.is_ascii_digit() {
            let mut j = i;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'.') {
                j += 1;
            }
            (SqlTokenKind::Number, j)
        } else if is_word_start(c) {
            let mut j = i;
            for ch in rest.chars() {
                if is_word_part(ch) {
                    j += ch.len_utf8();
                } else {
                    break;
                }
            }
            let word = &text[i..j];
            if word.eq_ignore_ascii_case(PLACEHOLDER) {
                (SqlTokenKind::Placeholder, j)
            } else {
                (SqlTokenKind::Word, j)
            }
        } else {
            (SqlTokenKind::Punct, i + c.len_utf8())
        };
        let token_depth = depth;
        if kind == SqlTokenKind::Punct {
            if c == '(' {
                depth += 1;
            } else if c == ')' {
                if depth == 0 {
                    balanced = false;
                } else {
                    depth -= 1;
                }
            }
        }
        i = end.max(start + 1);
        tokens.push(SqlToken {
            kind,
            range: start..end.max(start + 1).min(text.len()),
            depth: token_depth,
        });
    }
    balanced &= depth == 0;
    SqlTokens { tokens, balanced }
}

/// The end of a string that starts at `start` with `quote`, doubling the quote to escape it, and whether it closed.
fn scan_quoted(text: &str, start: usize, quote: char) -> (usize, bool) {
    let mut chars = text[start + 1..].char_indices().peekable();
    while let Some((offset, c)) = chars.next() {
        if c == quote {
            if chars.peek().is_some_and(|(_, next)| *next == quote) {
                chars.next();
                continue;
            }
            return (start + 1 + offset + 1, true);
        }
    }
    (text.len(), false)
}

/// The end of a bracketed name, where `]]` is a `]`.
fn scan_bracket(text: &str, start: usize) -> (usize, bool) {
    let mut chars = text[start + 1..].char_indices().peekable();
    while let Some((offset, c)) = chars.next() {
        if c == ']' {
            if chars.peek().is_some_and(|(_, next)| *next == ']') {
                chars.next();
                continue;
            }
            return (start + 1 + offset + 1, true);
        }
    }
    (text.len(), false)
}

/// What the text does to tables.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SqlFacts {
    /// The first word of the text, upper case. Empty for an empty text.
    pub verb: String,
    /// Tables named after `FROM` and `JOIN`, upper case, sorted, without duplicates.
    pub read_tables: Vec<String>,
    /// Tables named after `INSERT INTO`, `MERGE INTO`, `UPDATE`, `DELETE FROM`, `TRUNCATE TABLE`, `DROP TABLE`,
    /// `CREATE TABLE` and `ALTER TABLE`, upper case, sorted, without duplicates.
    pub write_tables: Vec<String>,
    /// `Some(true)` when a write statement is found, `Some(false)` for a `SELECT` with no write, `None` when no literal
    /// verb leads or the verb is neither (`EXEC`).
    pub writes: Option<bool>,
    /// `true` when a table name or the verb is a placeholder, or the text is empty.
    pub unresolved: bool,
}

fn significant(tokens: &[SqlToken], mut index: usize) -> Option<usize> {
    while index < tokens.len() {
        if tokens[index].kind != SqlTokenKind::Comment {
            return Some(index);
        }
        index += 1;
    }
    None
}

fn word_is(tokens: &[SqlToken], text: &str, index: usize, word: &str) -> bool {
    tokens
        .get(index)
        .is_some_and(|t| t.kind == SqlTokenKind::Word && t.text(text).eq_ignore_ascii_case(word))
}

fn unquote(raw: &str) -> String {
    raw.trim_matches(|c| matches!(c, '[' | ']' | '"'))
        .to_ascii_uppercase()
}

/// The table name that starts at `index`: `a.b.c` gives `C`. `None` when no name starts there (a `(` for a subquery).
/// The flag is `true` when the last part is a placeholder or empty.
fn object_name(tokens: &[SqlToken], text: &str, index: usize) -> Option<(Option<String>, bool)> {
    let first = significant(tokens, index)?;
    let part = |i: usize| -> Option<(Option<String>, bool)> {
        let t = tokens.get(i)?;
        match t.kind {
            SqlTokenKind::Word | SqlTokenKind::BracketIdent | SqlTokenKind::QuotedIdent => {
                Some((Some(unquote(t.text(text))), false))
            }
            SqlTokenKind::Placeholder => Some((None, true)),
            _ => None,
        }
    };
    let mut last = part(first)?;
    let mut at = first;
    loop {
        let dot = significant(tokens, at + 1);
        let is_dot = dot
            .is_some_and(|d| tokens[d].kind == SqlTokenKind::Punct && tokens[d].text(text) == ".");
        if !is_dot {
            break;
        }
        let Some(next) = dot.and_then(|d| significant(tokens, d + 1)) else {
            // A trailing dot leaves the name empty.
            return Some((None, true));
        };
        let Some(next_part) = part(next) else {
            return Some((None, true));
        };
        last = next_part;
        at = next;
    }
    Some(last)
}

/// Reads the tables a SQL text reads and writes.
pub(crate) fn facts(tokens: &SqlTokens, text: &str) -> SqlFacts {
    let toks = &tokens.tokens;
    let Some(first) = significant(toks, 0) else {
        return SqlFacts {
            writes: None,
            unresolved: true,
            ..SqlFacts::default()
        };
    };
    let verb = toks[first].text(text).to_ascii_uppercase();
    let mut reads: Vec<String> = Vec::new();
    let mut writes: Vec<String> = Vec::new();
    let mut unresolved = false;
    let mut add = |set: &mut Vec<String>, name: Option<(Option<String>, bool)>| {
        if let Some((name, placeholder)) = name {
            match name {
                // Temporary tables (`#t`) and table variables (`@t`) are not tables of the database.
                Some(name) if name.starts_with(['#', '@']) => {}
                Some(name) if !name.is_empty() && !placeholder => {
                    if !set.contains(&name) {
                        set.push(name);
                    }
                }
                _ => unresolved = true,
            }
        }
    };
    let write_phrases: [(&str, Option<&str>); 8] = [
        ("INSERT", Some("INTO")),
        ("MERGE", Some("INTO")),
        ("UPDATE", None),
        ("DELETE", Some("FROM")),
        ("TRUNCATE", Some("TABLE")),
        ("DROP", Some("TABLE")),
        ("CREATE", Some("TABLE")),
        ("ALTER", Some("TABLE")),
    ];
    for (index, token) in toks.iter().enumerate() {
        if token.kind != SqlTokenKind::Word {
            continue;
        }
        let word = token.text(text);
        if word.eq_ignore_ascii_case("FROM") || word.eq_ignore_ascii_case("JOIN") {
            add(&mut reads, object_name(toks, text, index + 1));
            continue;
        }
        for (lead, follow) in write_phrases {
            if !word.eq_ignore_ascii_case(lead) {
                continue;
            }
            match follow {
                None => add(&mut writes, object_name(toks, text, index + 1)),
                Some(follow) => {
                    if let Some(next) = significant(toks, index + 1)
                        && word_is(toks, text, next, follow)
                    {
                        let mut at = next + 1;
                        // `IF EXISTS` and `IF NOT EXISTS` come before the name.
                        if let Some(i) =
                            significant(toks, at).filter(|i| word_is(toks, text, *i, "IF"))
                        {
                            at = i + 1;
                            if let Some(n) =
                                significant(toks, at).filter(|n| word_is(toks, text, *n, "NOT"))
                            {
                                at = n + 1;
                            }
                            if let Some(e) =
                                significant(toks, at).filter(|e| word_is(toks, text, *e, "EXISTS"))
                            {
                                at = e + 1;
                            }
                        }
                        add(&mut writes, object_name(toks, text, at));
                    }
                }
            }
        }
    }
    reads.sort();
    writes.sort();
    let write_flag = if !writes.is_empty() {
        Some(true)
    } else if verb == "SELECT" {
        Some(false)
    } else {
        unresolved = true;
        None
    };
    SqlFacts {
        verb,
        read_tables: reads,
        write_tables: writes,
        writes: write_flag,
        unresolved,
    }
}

/// Tokenises `text` and reads its facts.
pub(crate) fn analyse(text: &str) -> (SqlTokens, SqlFacts) {
    let tokens = tokenize(text);
    let facts = facts(&tokens, text);
    (tokens, facts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<SqlTokenKind> {
        tokenize(text).tokens.iter().map(|t| t.kind).collect()
    }

    #[test]
    fn tokenises_strings_comments_and_names() {
        use SqlTokenKind::*;
        assert_eq!(
            kinds("select 'a''b', [c d] from \"t\" -- tail\n"),
            vec![
                Word,
                String,
                Punct,
                BracketIdent,
                Word,
                QuotedIdent,
                Comment
            ]
        );
        assert_eq!(kinds("a /* x /* y */ z */ b"), vec![Word, Comment, Word]);
    }

    #[test]
    fn keywords_inside_strings_and_comments_are_not_words() {
        let f = analyse("select a from t where x = 'from other' /* join third */").1;
        assert_eq!(f.read_tables, vec!["T"]);
    }

    #[test]
    fn tracks_depth_and_balance() {
        let t = tokenize("a (b (c)) d");
        assert!(t.balanced);
        let depths: Vec<u32> = t.tokens.iter().map(|t| t.depth).collect();
        assert_eq!(depths, vec![0, 0, 1, 1, 2, 2, 1, 0]);
        assert!(!tokenize("a (b").balanced);
        assert!(!tokenize("a b)").balanced);
        assert!(!tokenize("a 'b").balanced);
        assert!(!tokenize("a /* b").balanced);
        assert!(!tokenize("a [b").balanced);
    }

    #[test]
    fn reads_and_writes() {
        let f = analyse("select * from dbo.Orders o join [Lines] l on o.a = l.a").1;
        assert_eq!(f.read_tables, vec!["LINES", "ORDERS"]);
        assert_eq!(f.writes, Some(false));
        assert!(!f.unresolved);

        let f = analyse("delete from Orders where a = 1").1;
        assert_eq!(f.write_tables, vec!["ORDERS"]);
        assert_eq!(f.read_tables, vec!["ORDERS"]);
        assert_eq!(f.writes, Some(true));

        let f = analyse("insert into T1 (a) values (1)").1;
        assert_eq!(f.write_tables, vec!["T1"]);
        let f = analyse("update T2 set a = 1").1;
        assert_eq!(f.write_tables, vec!["T2"]);
    }

    #[test]
    fn placeholders_leave_a_table_unresolved() {
        let f = analyse("select a from QQPH where b = 1").1;
        assert!(f.unresolved);
        assert!(f.read_tables.is_empty());
        let f = analyse("select a from SEED.QQPH").1;
        assert!(f.unresolved);
        let f = analyse("select a from QQPH.T").1;
        assert!(!f.unresolved);
        assert_eq!(f.read_tables, vec!["T"]);
        let f = analyse("QQPH where a = 1").1;
        assert_eq!(f.writes, None);
        assert!(f.unresolved);
    }

    #[test]
    fn a_subquery_after_from_names_no_table() {
        let f = analyse("select a from (select b from t) x").1;
        assert_eq!(f.read_tables, vec!["T"]);
        assert!(!f.unresolved);
    }

    #[test]
    fn temporary_tables_and_if_exists_are_not_table_names() {
        let f = analyse("drop table if exists #t; select a from #t").1;
        assert!(f.write_tables.is_empty());
        assert!(f.read_tables.is_empty());
        let f = analyse("drop table if not exists real1").1;
        assert_eq!(f.write_tables, vec!["REAL1"]);
    }

    #[test]
    fn an_empty_text_is_unresolved() {
        let f = analyse("   ").1;
        assert!(f.unresolved);
        assert_eq!(f.writes, None);
    }

    #[test]
    fn exec_has_no_write_flag() {
        let f = analyse("exec sp_x 1").1;
        assert_eq!(f.writes, None);
        assert!(f.unresolved);
        assert_eq!(f.verb, "EXEC");
    }
}
