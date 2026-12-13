//! Hand-written helpers on the typed tree.
//!
//! The generated nodes expose the grammar; this module answers per-node questions about it: the value of a string
//! literal, what a bracket reference names, which clauses, table and alias a database statement has, and the names of a
//! program, a label reference or a call. How a script splits into units and where a call goes are semantic questions,
//! answered by `biome_l4g_semantic`. Names are case-insensitive in the language, so every helper that returns a name as
//! text returns it upper case, without the `$` of a label. Ranges always point at the source as written.

use crate::{
    AnyL4gCallTarget, AnyL4gClause, AnyL4gExpression, AnyL4gFileName, AnyL4gForHeader,
    AnyL4gParameter, L4gAliasBinding, L4gCallStatement, L4gClassReference, L4gClauseList,
    L4gDatabaseStatement, L4gFieldReference, L4gFileDeclarationStatement, L4gForStatement,
    L4gFromClause, L4gFuncExpression, L4gLabelReference, L4gSqlClause, L4gStringLiteralExpression,
    L4gSubprogStatement, L4gSyntaxKind, L4gSyntaxToken, L4gWhereClause,
};
use biome_rowan::{AstNode, AstNodeList, AstSeparatedList, TextRange, TextSize};

/// Normalises a name for comparison: trimmed, without a leading `$`, upper case.
pub fn normalize_name(text: &str) -> String {
    text.trim().trim_start_matches('$').to_ascii_uppercase()
}

fn token_name(token: &L4gSyntaxToken) -> String {
    normalize_name(token.text_trimmed())
}

// ---------------------------------------------------------------------------------------------------------------------
// Strings
// ---------------------------------------------------------------------------------------------------------------------

/// The value of a string literal: the text between the delimiters with a doubled delimiter read as one.
///
/// Both `"` and `'` delimit a string. The doubling rule is an assumption, not a documented fact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct L4gStringValue {
    /// The unescaped text.
    pub text: String,
    /// Offsets in `text` at which one source byte was dropped by unescaping (the second byte of a doubled delimiter).
    dropped_at: Vec<usize>,
    /// Where the text between the delimiters starts in the source.
    content_start: TextSize,
}

impl L4gStringValue {
    /// Parses a literal as it is written, with its delimiters. `start` is the offset of the first byte of `raw`.
    pub fn parse(raw: &str, start: TextSize) -> Self {
        let Some(delimiter) = raw.chars().next().filter(|c| matches!(c, '"' | '\'')) else {
            return Self {
                text: raw.to_string(),
                dropped_at: Vec::new(),
                content_start: start,
            };
        };
        let mut rest = &raw[1..];
        let mut text = String::with_capacity(rest.len());
        let mut dropped_at = Vec::new();
        // Both delimiters are ASCII, so every match is a UTF-8 boundary.
        let quote = delimiter as u8;
        loop {
            let Some(at) = rest.as_bytes().iter().position(|&b| b == quote) else {
                text.push_str(rest);
                break;
            };
            if rest.as_bytes().get(at + 1) != Some(&quote) {
                text.push_str(&rest[..at]);
                break;
            }
            text.push_str(&rest[..=at]);
            dropped_at.push(text.len());
            rest = &rest[at + 2..];
        }
        Self {
            text,
            dropped_at,
            content_start: start + TextSize::from(1),
        }
    }

    /// The source offset of the byte at `local` in the unescaped text.
    fn source_offset(&self, local: usize) -> TextSize {
        let dropped = self.dropped_at.partition_point(|&offset| offset <= local);
        let offset = u32::try_from(local + dropped).unwrap_or(u32::MAX);
        self.content_start + TextSize::from(offset)
    }

    /// The source range of `local` (a byte range of the unescaped text).
    pub fn source_range(&self, local: std::ops::Range<usize>) -> TextRange {
        TextRange::new(
            self.source_offset(local.start),
            self.source_offset(local.end),
        )
    }
}

#[test]
fn literal_offsets_track_doubled_quotes_after_multibyte_text() {
    for quote in ['\'', '"'] {
        let raw = format!("{quote}é{quote}{quote}{quote}{quote}猫{quote}ignored");
        let value = L4gStringValue::parse(&raw, TextSize::from(10));
        assert_eq!(value.text, format!("é{quote}{quote}猫"));
        for (local, source) in [(0, 11), (2, 13), (3, 15), (4, 17), (7, 20)] {
            assert_eq!(value.source_offset(local), TextSize::from(source));
        }
        let open = format!("{quote}é{quote}{quote}猫");
        assert_eq!(
            L4gStringValue::parse(&open, TextSize::from(0)).text,
            format!("é{quote}猫")
        );
    }
}

impl L4gStringLiteralExpression {
    /// The unescaped value, or `None` when the literal token is missing.
    pub fn string_value(&self) -> Option<L4gStringValue> {
        let token = self.value_token().ok()?;
        Some(L4gStringValue::parse(
            token.text_trimmed(),
            token.text_trimmed_range().start(),
        ))
    }

    /// The unescaped text of the literal.
    pub fn value(&self) -> Option<String> {
        self.string_value().map(|v| v.text)
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Bracket references: `[F:ALIAS]FIELD`, `[ALIAS]`, `[L]X`, `[M:MASK]F`, `[S]`
// ---------------------------------------------------------------------------------------------------------------------

/// What a bracket names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum L4gClassKind {
    /// `[F:ALIAS]`: a file alias, written with the file class.
    File,
    /// `[ALIAS]`: a file alias without a class.
    Alias,
    /// `[M:MASK]`: a mask.
    Mask,
    /// `[L]`, `[S]`, `[V]`: one letter without a class is a scope code, not an alias.
    Scope,
    /// Any other class prefix, or an empty bracket.
    Other,
}

impl L4gClassReference {
    /// The name between the brackets, upper case: the alias, mask or scope code.
    pub fn alias_name(&self) -> Option<String> {
        Some(token_name(&self.alias()?.value_token().ok()?))
    }

    /// What the bracket names. A single letter without a prefix is a scope code.
    pub fn kind(&self) -> L4gClassKind {
        let prefix = self
            .prefix()
            .and_then(|p| p.value_token().ok())
            .map(|t| token_name(&t));
        match (prefix.as_deref(), self.alias_name()) {
            (Some("F"), Some(_)) => L4gClassKind::File,
            (Some("M"), Some(_)) => L4gClassKind::Mask,
            (Some(_), _) | (None, None) => L4gClassKind::Other,
            (None, Some(name)) if name.len() == 1 => L4gClassKind::Scope,
            (None, Some(_)) => L4gClassKind::Alias,
        }
    }

    /// The file alias this bracket names, for the kinds [`L4gClassKind::File`] and [`L4gClassKind::Alias`].
    pub fn table_alias(&self) -> Option<String> {
        matches!(self.kind(), L4gClassKind::File | L4gClassKind::Alias)
            .then(|| self.alias_name())
            .flatten()
    }

    /// The mask this bracket names, for [`L4gClassKind::Mask`].
    pub fn mask_name(&self) -> Option<String> {
        (self.kind() == L4gClassKind::Mask)
            .then(|| self.alias_name())
            .flatten()
    }
}

impl L4gFieldReference {
    /// What the class part names.
    pub fn class_kind(&self) -> Option<L4gClassKind> {
        self.class().ok().map(|c| c.kind())
    }

    /// The file alias of the class part.
    pub fn table_alias(&self) -> Option<String> {
        self.class().ok()?.table_alias()
    }

    /// The field name, upper case.
    pub fn field_name(&self) -> Option<String> {
        Some(token_name(&self.field().ok()?.value_token().ok()?))
    }

    /// The range of the field name.
    pub fn field_range(&self) -> Option<TextRange> {
        Some(self.field().ok()?.value_token().ok()?.text_trimmed_range())
    }
}

/// The class reference at the left edge of an expression: `[A]` in `[A]KEY = x`, `[F:A]`, or the expression itself.
pub fn leftmost_class_reference(expression: &AnyL4gExpression) -> Option<L4gClassReference> {
    expression
        .syntax()
        .descendants()
        .find_map(L4gClassReference::cast)
}

// ---------------------------------------------------------------------------------------------------------------------
// Clauses
// ---------------------------------------------------------------------------------------------------------------------

impl L4gClauseList {
    /// The first `Where` clause.
    pub fn where_clause(&self) -> Option<L4gWhereClause> {
        self.iter().find_map(|c| match c {
            AnyL4gClause::L4gWhereClause(c) => Some(c),
            _ => None,
        })
    }

    /// The first `Sql` clause.
    pub fn sql_clause(&self) -> Option<L4gSqlClause> {
        self.iter().find_map(|c| match c {
            AnyL4gClause::L4gSqlClause(c) => Some(c),
            _ => None,
        })
    }

    /// The first `From` clause.
    pub fn from_clause(&self) -> Option<L4gFromClause> {
        self.iter().find_map(|c| match c {
            AnyL4gClause::L4gFromClause(c) => Some(c),
            _ => None,
        })
    }

    /// The class reference of each target of the first `As` clause: `[ALIAS]` in `As [ALIAS]`.
    pub fn as_targets(&self) -> Vec<L4gClassReference> {
        self.iter()
            .find_map(|c| match c {
                AnyL4gClause::L4gAsClause(c) => Some(c),
                _ => None,
            })
            .map_or_default(|clause| {
                clause
                    .targets()
                    .iter()
                    .flatten()
                    .filter_map(|e| leftmost_class_reference(&e))
                    .collect()
            })
    }
}

/// How a database statement touches a table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum L4gTableAccess {
    /// `Read`, `Readlock`, `Look` and `Filter`.
    Read,
    /// `Write`, `Rewrite`, `Delete` and `Update`.
    Write,
    /// `Link`, transactions and `Execsql`: no table of their own.
    NoTable,
}

/// The verbs of a database statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum L4gDatabaseVerb {
    Read,
    Readlock,
    Look,
    Link,
    Filter,
    Write,
    Rewrite,
    Delete,
    Update,
    Trbegin,
    Commit,
    Rollback,
    Execsql,
}

impl L4gDatabaseVerb {
    /// How the verb touches a table.
    pub fn access(self) -> L4gTableAccess {
        match self {
            Self::Read | Self::Readlock | Self::Look | Self::Filter => L4gTableAccess::Read,
            Self::Write | Self::Rewrite | Self::Delete | Self::Update => L4gTableAccess::Write,
            Self::Link | Self::Trbegin | Self::Commit | Self::Rollback | Self::Execsql => {
                L4gTableAccess::NoTable
            }
        }
    }

    /// `true` for `Trbegin`, `Commit` and `Rollback`.
    pub fn is_transaction(self) -> bool {
        matches!(self, Self::Trbegin | Self::Commit | Self::Rollback)
    }
}

impl L4gDatabaseStatement {
    /// The verb as an enum.
    pub fn verb_kind(&self) -> Option<L4gDatabaseVerb> {
        Some(match self.verb().ok()?.kind() {
            L4gSyntaxKind::READ_KW => L4gDatabaseVerb::Read,
            L4gSyntaxKind::READLOCK_KW => L4gDatabaseVerb::Readlock,
            L4gSyntaxKind::LOOK_KW => L4gDatabaseVerb::Look,
            L4gSyntaxKind::LINK_KW => L4gDatabaseVerb::Link,
            L4gSyntaxKind::FILTER_KW => L4gDatabaseVerb::Filter,
            L4gSyntaxKind::WRITE_KW => L4gDatabaseVerb::Write,
            L4gSyntaxKind::REWRITE_KW => L4gDatabaseVerb::Rewrite,
            L4gSyntaxKind::DELETE_KW => L4gDatabaseVerb::Delete,
            L4gSyntaxKind::UPDATE_KW => L4gDatabaseVerb::Update,
            L4gSyntaxKind::TRBEGIN_KW => L4gDatabaseVerb::Trbegin,
            L4gSyntaxKind::COMMIT_KW => L4gDatabaseVerb::Commit,
            L4gSyntaxKind::ROLLBACK_KW => L4gDatabaseVerb::Rollback,
            L4gSyntaxKind::EXECSQL_KW => L4gDatabaseVerb::Execsql,
            _ => return None,
        })
    }

    /// The class reference at the left edge of the first target that has one: `[A]` in `Read [A]KEY = x` and in
    /// `Read [A] KEY = x`.
    pub fn head(&self) -> Option<L4gClassReference> {
        self.targets()
            .iter()
            .flatten()
            .find_map(|e| leftmost_class_reference(&e))
    }

    /// The alias the statement works on: the file alias of [`Self::head`]. For `Link` this is the first linked alias;
    /// the alias `Link` creates is in its `As` clause.
    pub fn alias(&self) -> Option<String> {
        self.head()?.table_alias()
    }

    /// The aliases a `Link` combines: every file alias written before its `As` clause, in order, without duplicates.
    /// That covers the targets and the keys after `With`.
    pub fn linked_aliases(&self) -> Vec<String> {
        let declared: Vec<TextRange> = self
            .clauses()
            .as_targets()
            .iter()
            .map(|c| c.syntax().text_trimmed_range())
            .collect();
        let mut out: Vec<String> = Vec::new();
        for class in self
            .syntax()
            .descendants()
            .filter_map(L4gClassReference::cast)
        {
            if declared.contains(&class.syntax().text_trimmed_range()) {
                continue;
            }
            if let Some(alias) = class.table_alias()
                && !out.contains(&alias)
            {
                out.push(alias);
            }
        }
        out
    }
}

/// The table or the dynamic name of a file declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum L4gTableName {
    /// `Local File TABLE [ALIAS]`, `FOLDER.TABLE` (the table is the last part) or `"TABLE"`.
    Named(String),
    /// `Local File = EXPRESSION [ALIAS]`: known only at run time.
    Dynamic,
}

/// One `TABLE [ALIAS]` of a `Local File` declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct L4gFileDeclaration {
    pub table: Option<L4gTableName>,
    pub alias: Option<String>,
    pub alias_range: Option<TextRange>,
}

impl L4gAliasBinding {
    fn name_token(&self) -> Option<L4gSyntaxToken> {
        self.name()?.value_token().ok()
    }
}

impl L4gFileDeclarationStatement {
    /// Every `TABLE [ALIAS]` the statement declares.
    pub fn declarations(&self) -> Vec<L4gFileDeclaration> {
        self.declarators()
            .iter()
            .flatten()
            .filter_map(|declarator| {
                let declarator = declarator.as_l4g_file_declarator()?;
                let table = declarator.name().and_then(|name| match name {
                    AnyL4gFileName::L4gLiteralName(n) => {
                        Some(L4gTableName::Named(token_name(&n.value_token().ok()?)))
                    }
                    AnyL4gFileName::L4gQualifiedName(n) => {
                        let last = n.parts().iter().flatten().last()?;
                        let last = last.as_l4g_literal_name()?.value_token().ok()?;
                        Some(L4gTableName::Named(token_name(&last)))
                    }
                    AnyL4gFileName::L4gStringLiteralExpression(s) => {
                        s.value().map(|v| L4gTableName::Named(normalize_name(&v)))
                    }
                    AnyL4gFileName::L4gDynamicFileName(_) => Some(L4gTableName::Dynamic),
                });
                let alias = declarator.alias().and_then(|a| a.name_token());
                Some(L4gFileDeclaration {
                    table,
                    alias: alias.as_ref().map(token_name),
                    alias_range: alias.as_ref().map(L4gSyntaxToken::text_trimmed_range),
                })
            })
            .collect()
    }
}

impl L4gSubprogStatement {
    fn name_token(&self) -> Option<L4gSyntaxToken> {
        self.name().ok()?.value_token().ok()
    }

    /// The name of the unit, upper case.
    pub fn name_text(&self) -> Option<String> {
        self.name_token().as_ref().map(token_name)
    }

    /// The parameter names with their ranges, in order.
    pub fn parameter_names(&self) -> Vec<(String, TextRange)> {
        let Some(parameters) = self.parameters() else {
            return Vec::new();
        };
        parameters
            .parameters()
            .iter()
            .flatten()
            .filter_map(|p| match p {
                AnyL4gParameter::L4gNameBinding(n) => {
                    let token = n.value_token().ok()?;
                    Some((token_name(&token), token.text_trimmed_range()))
                }
                AnyL4gParameter::L4gBogusParameter(_) => None,
            })
            .collect()
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Labels and calls
// ---------------------------------------------------------------------------------------------------------------------

impl L4gLabelReference {
    /// The label name, upper case, without `$`.
    pub fn name_text(&self) -> Option<String> {
        Some(token_name(&self.value_token().ok()?))
    }
}

impl L4gCallStatement {
    /// The called name, upper case. `None` for `Call =EXPRESSION`.
    pub fn name_text(&self) -> Option<String> {
        match self.name().ok()? {
            AnyL4gCallTarget::L4gNameReference(n) => Some(token_name(&n.value_token().ok()?)),
            AnyL4gCallTarget::L4gDynamicCallTarget(_) => None,
        }
    }
}

impl L4gFuncExpression {
    /// The script and name of `func SCRIPT.NAME(...)`: the script is `None` for `func NAME(...)`.
    pub fn script_and_name(&self) -> Option<(Option<String>, String)> {
        let parts: Vec<String> = self
            .name()
            .ok()?
            .parts()
            .iter()
            .flatten()
            .filter_map(|p| Some(token_name(&p.as_l4g_literal_name()?.value_token().ok()?)))
            .collect();
        let (last, rest) = parts.split_last()?;
        Some(((!rest.is_empty()).then(|| rest.join(".")), last.clone()))
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// For statements
// ---------------------------------------------------------------------------------------------------------------------

impl L4gForStatement {
    /// The class reference at the left edge of the key of a `For [ALIAS]KEY = ...` loop, if the header is a key header.
    pub fn key_head(&self) -> Option<L4gClassReference> {
        match self.header().ok()? {
            AnyL4gForHeader::L4gForKeyHeader(h) => leftmost_class_reference(&h.key()?),
            _ => None,
        }
    }

    /// The file alias a `For [ALIAS]KEY = ...` loop reads.
    pub fn key_alias(&self) -> Option<String> {
        self.key_head()?.table_alias()
    }
}
