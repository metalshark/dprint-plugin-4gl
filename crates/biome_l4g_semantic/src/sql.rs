//! A SQL Server and Oracle tokeniser and the facts read from it.
//!
//! A script builds SQL as a string from literal pieces and variables. The assembled text, with a placeholder for every
//! variable piece, is tokenized here: strings, comments, quoted identifiers, brackets and words are kept apart, so a rule
//! can look for keywords without matching inside a string. This is not a SQL parser. It does not build a tree; it gives
//! the parenthesis depth of each token and the tables a statement reads or writes. A text it cannot balance is
//! reported through [`SqlTokens::balanced`].

use std::ops::Range;

/// Database selected by an X3 `From` expression. Dynamic selectors can use either dialect.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum SqlDialect {
    SqlServer,
    Oracle,
    #[default]
    Unknown,
}

impl SqlDialect {
    pub fn from_selector(selector: Option<&str>) -> Self {
        match selector {
            Some("5" | "S" | "s") => Self::SqlServer,
            Some("3" | "O" | "o") => Self::Oracle,
            _ => Self::Unknown,
        }
    }
}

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
    /// Remove one pair of identifier delimiters, keeping the contents intact.
    pub fn identifier<'a>(&self, source: &'a str) -> &'a str {
        let raw = self.text(source);
        match self.kind {
            SqlTokenKind::BracketIdent => raw.strip_prefix('[').and_then(|s| s.strip_suffix(']')),
            SqlTokenKind::QuotedIdent => raw.strip_prefix('"').and_then(|s| s.strip_suffix('"')),
            _ => None,
        }
        .unwrap_or(raw)
    }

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
    tokenize_for(text, SqlDialect::Unknown)
}

fn tokenize_for(text: &str, dialect: SqlDialect) -> SqlTokens {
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
            let (end, closed) = scan_comment(bytes, i, dialect != SqlDialect::Oracle);
            balanced &= closed;
            (SqlTokenKind::Comment, end)
        } else if matches!(c, '\'' | '"' | '[') {
            let (kind, close) = match c {
                '\'' => (SqlTokenKind::String, b'\''),
                '"' => (SqlTokenKind::QuotedIdent, b'"'),
                _ => (SqlTokenKind::BracketIdent, b']'),
            };
            let (end, closed) = scan_delimited(bytes, i, close);
            balanced &= closed;
            (kind, end)
        } else if c.is_ascii_digit() {
            let mut j = i;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'.') {
                j += 1;
            }
            (SqlTokenKind::Number, j)
        } else if is_word_start(c)
            || (c == ':' && dialect != SqlDialect::SqlServer && rest[1..].starts_with(is_word_part))
        {
            let mut j = i + c.len_utf8();
            for ch in rest.chars().skip(1) {
                if is_word_part(ch) {
                    j += ch.len_utf8();
                } else {
                    break;
                }
            }
            let word = &text[i..j];
            if bytes.get(j) == Some(&b'\'') && word.eq_ignore_ascii_case("N") {
                let (end, closed) = scan_delimited(bytes, j, b'\'');
                balanced &= closed;
                (SqlTokenKind::String, end)
            } else if dialect != SqlDialect::SqlServer
                && bytes.get(j) == Some(&b'\'')
                && (word.eq_ignore_ascii_case("Q") || word.eq_ignore_ascii_case("NQ"))
            {
                let end = alternative_quote_end(&text[j + 1..]);
                balanced &= end.is_some();
                (SqlTokenKind::String, end.map_or(text.len(), |n| j + 1 + n))
            } else if word.eq_ignore_ascii_case(PLACEHOLDER) {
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

/// Oracle q'…' uses paired brackets or a repeated delimiter, including multibyte characters.
fn alternative_quote_end(body: &str) -> Option<usize> {
    let open = body.chars().next()?;
    let close = match open {
        '[' => ']',
        '(' => ')',
        '{' => '}',
        '<' => '>',
        c if c.is_whitespace() => return None,
        c => c,
    };
    body.char_indices().skip(1).find_map(|(i, c)| {
        let end = i + c.len_utf8();
        (c == close && body.as_bytes().get(end) == Some(&b'\'')).then_some(end + 1)
    })
}

/// T-SQL block comments nest. ASCII delimiters cannot occur inside a UTF-8 character.
fn scan_comment(bytes: &[u8], start: usize, nested: bool) -> (usize, bool) {
    let mut level = 1usize;
    let mut i = start + 2;
    while i + 1 < bytes.len() {
        match (bytes[i], bytes[i + 1]) {
            (b'/', b'*') if nested => level += 1,
            (b'*', b'/') => {
                level -= 1;
                if level == 0 {
                    return (i + 2, true);
                }
            }
            _ => {
                i += 1;
                continue;
            }
        }
        i += 2;
    }
    (bytes.len(), false)
}

/// Strings, quoted identifiers and bracketed names escape the closing byte by doubling it.
fn scan_delimited(bytes: &[u8], start: usize, close: u8) -> (usize, bool) {
    let mut i = start + 1;
    while let Some(&byte) = bytes.get(i) {
        i += 1;
        if byte == close {
            if bytes.get(i) != Some(&close) {
                return (i, true);
            }
            i += 1;
        }
    }
    (bytes.len(), false)
}

/// What the text does to tables.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SqlFacts {
    /// The first word of the text, upper case. Empty for an empty text.
    pub verb: String,
    /// Tables named after `FROM` and `JOIN`, upper case, sorted, without duplicates.
    pub read_tables: Vec<String>,
    /// Tables targeted by `INSERT`, `MERGE`, `UPDATE`, `DELETE`, `TRUNCATE TABLE`, `DROP TABLE`,
    /// `CREATE TABLE` and `ALTER TABLE`, upper case, sorted, without duplicates.
    pub write_tables: Vec<String>,
    /// `Some(true)` when a write statement is found, `Some(false)` for a `SELECT` with no write, `None` when no literal
    /// verb leads or the verb is neither (`EXEC`).
    pub writes: Option<bool>,
    /// `true` when a table name or the verb is a placeholder, or the text is empty.
    pub unresolved: bool,
}

/// Match an unquoted SQL word, ignoring ASCII case. Most candidates can be
/// rejected by byte length before looking at the source.
#[inline]
pub fn word_is(tokens: &[SqlToken], text: &str, index: usize, word: &str) -> bool {
    tokens.get(index).is_some_and(|t| {
        t.kind == SqlTokenKind::Word
            && t.range.len() == word.len()
            && text
                .as_bytes()
                .get(t.range.clone())
                .is_some_and(|bytes| bytes.eq_ignore_ascii_case(word.as_bytes()))
    })
}

/// Split significant tokens on outer semicolons.
pub fn statements<'a>(
    text: &'a str,
    tokens: &'a [SqlToken],
) -> impl Iterator<Item = &'a [SqlToken]> {
    tokens
        .split(move |t| t.depth == 0 && t.kind == SqlTokenKind::Punct && t.text(text) == ";")
        .filter(|s| !s.is_empty())
}

/// A CTE body lives inside parentheses, so its verbs never start the main query.
pub fn main_query<'a>(text: &str, s: &'a [SqlToken]) -> &'a [SqlToken] {
    if word_is(s, text, 0, "WITH")
        && let Some(i) = s.iter().position(|t| {
            t.depth == 0
                && t.kind == SqlTokenKind::Word
                && ["SELECT", "UPDATE", "DELETE", "INSERT", "MERGE"]
                    .iter()
                    .any(|w| t.text(text).eq_ignore_ascii_case(w))
        })
    {
        &s[i..]
    } else {
        s
    }
}

/// Match punctuation at a token index.
#[inline]
pub fn punct(tokens: &[SqlToken], text: &str, i: usize, p: &str) -> bool {
    tokens.get(i).is_some_and(|t| {
        t.kind == SqlTokenKind::Punct && text.as_bytes().get(t.range.clone()) == Some(p.as_bytes())
    })
}

/// Skip a numeric TOP or a parenthesised expression, plus optional PERCENT and WITH TIES.
pub fn after_top(tokens: &[SqlToken], text: &str, i: usize) -> Option<usize> {
    if !word_is(tokens, text, i, "TOP") {
        return None;
    }
    let mut end = if tokens.get(i + 1)?.kind == SqlTokenKind::Number {
        i + 2
    } else if punct(tokens, text, i + 1, "(") {
        let depth = tokens[i].depth + 1;
        let close = (i + 2..tokens.len())
            .find(|&j| tokens[j].depth == depth && punct(tokens, text, j, ")"))?;
        if close == i + 2 {
            return None;
        }
        close + 1
    } else {
        return None;
    };
    end += usize::from(word_is(tokens, text, end, "PERCENT"));
    if word_is(tokens, text, end, "WITH") && word_is(tokens, text, end + 1, "TIES") {
        end += 2;
    }
    Some(end)
}

fn last_part(tokens: &[SqlToken], text: &str, start: usize) -> Option<usize> {
    let name = |i| {
        tokens.get(i).is_some_and(|t: &SqlToken| {
            matches!(
                t.kind,
                SqlTokenKind::Word
                    | SqlTokenKind::BracketIdent
                    | SqlTokenKind::QuotedIdent
                    | SqlTokenKind::Placeholder
            )
        })
    };
    if !name(start) {
        return None;
    }
    let mut at = start;
    while punct(tokens, text, at + 1, ".") && name(at + 2) {
        at += 2;
    }
    Some(at)
}

/// Last name part written by one statement. Resolve T-SQL UPDATE/DELETE aliases against outer sources.
pub fn write_target<'a>(tokens: &'a [SqlToken], text: &str) -> Option<&'a SqlToken> {
    let word = |i, w| word_is(tokens, text, i, w);
    let update = word(0, "UPDATE");
    let delete = word(0, "DELETE");
    if !(update || delete || word(0, "INSERT") || word(0, "MERGE")) {
        return None;
    }
    let mut start = after_top(tokens, text, 1).unwrap_or(1);
    let from = delete && word(start, "FROM");
    if from || word(start, "INTO") {
        start += 1;
    }
    let last = last_part(tokens, text, start)?;
    let target = &tokens[last];
    if (update || (delete && !from)) && start == last && target.kind != SqlTokenKind::Placeholder {
        let alias = target.identifier(text);
        for i in last + 1..tokens.len() {
            if tokens[i].depth != 0 || !(word(i, "FROM") || word(i, "JOIN")) {
                continue;
            }
            let Some(table) = last_part(tokens, text, i + 1) else {
                continue;
            };
            let a = table + 1 + usize::from(word(table + 1, "AS"));
            if tokens
                .get(a)
                .is_some_and(|t| t.identifier(text).eq_ignore_ascii_case(alias))
            {
                return Some(&tokens[table]);
            }
        }
    }
    Some(target)
}

/// Reads the tables a SQL text reads and writes.
pub(crate) fn facts(tokens: &SqlTokens, text: &str) -> SqlFacts {
    let code = tokens.significant();
    let toks = code.as_ref();
    let Some(first) = toks.first() else {
        return SqlFacts {
            unresolved: true,
            ..SqlFacts::default()
        };
    };
    let verb = first.text(text).to_ascii_uppercase();
    let mut reads = Vec::new();
    let mut writes = Vec::new();
    let mut unresolved = false;
    let mut add = |set: &mut Vec<String>, token: &SqlToken| {
        let name = token.identifier(text);
        if token.kind == SqlTokenKind::Placeholder || name.is_empty() {
            unresolved = true;
        } else if !name.starts_with(['#', '@']) {
            let name = name.to_ascii_uppercase();
            if !set.contains(&name) {
                set.push(name);
            }
        }
    };
    let mut select = false;
    let mut incomplete_name = false;
    for statement in statements(text, toks) {
        let query = main_query(text, statement);
        select |= word_is(query, text, 0, "SELECT");
        if let Some(target) = write_target(query, text) {
            add(&mut writes, target);
        }
    }
    let word = |i, w| word_is(toks, text, i, w);
    for (i, token) in toks.iter().enumerate() {
        if token.kind != SqlTokenKind::Word {
            continue;
        }
        if word(i, "FROM") || word(i, "JOIN") {
            if let Some(at) = last_part(toks, text, i + 1) {
                if punct(toks, text, at + 1, ".") {
                    incomplete_name = true;
                } else {
                    add(&mut reads, &toks[at]);
                }
            }
        } else if word(i + 1, "TABLE")
            && ["TRUNCATE", "DROP", "CREATE", "ALTER"]
                .iter()
                .any(|w| word(i, w))
        {
            let mut at = i + 2;
            if word(at, "IF") {
                at += 1;
                at += usize::from(word(at, "NOT"));
                at += usize::from(word(at, "EXISTS"));
            }
            if let Some(last) = last_part(toks, text, at) {
                add(&mut writes, &toks[last]);
            }
        }
    }
    reads.sort();
    writes.sort();
    let write_flag = if !writes.is_empty() {
        Some(true)
    } else if select {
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
        unresolved: unresolved || incomplete_name,
    }
}

/// Tokenises `text` and reads its facts.
#[cfg(test)]
fn analyse(text: &str) -> (SqlTokens, SqlFacts) {
    analyse_for(text, SqlDialect::Unknown)
}

pub(crate) fn analyse_for(text: &str, dialect: SqlDialect) -> (SqlTokens, SqlFacts) {
    let tokens = tokenize_for(text, dialect);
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
    fn dialect_literals_preserve_offsets_and_hide_keywords() {
        for literal in [
            "q'[it's select *]'",
            "Q'{it's } here}'",
            "nq'<a''b>'",
            "q'(a)'",
            "q'λit's λ'",
            "N'it''s'",
        ] {
            let text = format!("select {literal} from t");
            let (tokens, facts) = analyse_for(&text, SqlDialect::Oracle);
            assert!(tokens.balanced, "{text}");
            assert_eq!(tokens.tokens.len(), 4, "{text}");
            assert_eq!(tokens.tokens[1].kind, SqlTokenKind::String);
            assert_eq!(tokens.tokens[1].text(&text), literal);
            assert_eq!(facts.read_tables, ["T"]);
        }
        for text in ["q'", "q'[missing'", "nq'ñbroken"] {
            assert!(!tokenize(text).balanced);
        }
        for bind in [":id", ":123", ":café"] {
            let parts = tokenize_for(bind, SqlDialect::Oracle);
            assert_eq!(parts.tokens.len(), 1);
            assert_eq!(parts.tokens[0].text(bind), bind);
        }
        let sql = "select 1 /* outer /* inner */ 2";
        assert!(tokenize_for(sql, SqlDialect::Oracle).balanced);
        assert!(!tokenize_for(sql, SqlDialect::SqlServer).balanced);
    }

    #[test]
    fn escaped_sql_delimiters_keep_utf8_token_boundaries() {
        for raw in [
            "'é''猫'",
            "N'🙂''é'",
            "\"猫\"\"é\"",
            "[é]]猫]",
            "/*é/*🙂*/猫*/",
        ] {
            let text = format!("{raw},x");
            let tokens = tokenize_for(&text, SqlDialect::SqlServer);
            assert!(tokens.balanced, "{text}");
            assert_eq!(tokens.tokens[0].text(&text), raw);
            assert_eq!(tokens.tokens[1].text(&text), ",");
            let open = &raw[..raw.len() - 1];
            let incomplete = tokenize_for(open, SqlDialect::SqlServer);
            assert!(!incomplete.balanced, "{open}");
            assert_eq!(incomplete.tokens[0].text(open), open);
        }
    }

    #[test]
    fn writes_resolve_the_target_of_each_statement() {
        for text in [
            "update top (1) dbo.Orders set a=1",
            "update [o] set a=1 from dbo.Orders as o where o.id=1",
            "delete o from u join Orders o on u.id=o.id",
            "with src as (select a from u where id=1) update Orders set a=1",
            "merge into Orders o using u on (o.id=u.id) when matched then update set a=1",
            "merge Orders using u on u.id=Orders.id when matched then delete;",
        ] {
            assert_eq!(analyse(text).1.write_tables, ["ORDERS"], "{text}");
        }
        assert!(
            analyse("update #tmp set a=1; delete from @tmp")
                .1
                .write_tables
                .is_empty()
        );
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
        let f = analyse("select a from dbo.").1;
        assert!(f.unresolved && f.read_tables.is_empty());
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
