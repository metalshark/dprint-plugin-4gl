use biome_analyze::{Ast, Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::{
    AnyL4gExpression, L4gAssignmentStatement, L4gFieldReference, L4gRoot, L4gSqlClause,
    L4gStringLiteralExpression, L4gSyntaxKind, L4gWhereClause, syntax_ext::normalize_name,
};
use biome_rowan::{AstNode, Direction, TextRange, declare_node_union};
use rustc_hash::FxHashSet;

declare_lint_rule! {
    /// Disallow an `or` that is not grouped with parentheses.
    ///
    /// An `or` that is not grouped mixes tests on the key with tests on other fields, so the index cannot narrow the read.
    /// Group the `or` with parentheses and keep the key test in its own `and` branch.
    ///
    /// The rule checks the condition of a `Where` clause, and the condition text that a script builds in a variable
    /// (an `or` after an `and` in one literal). A variable that holds SQL text is left to the SQL rules.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Local Char FILTERA(200)
    /// FILTERA = " and [AAA]CODE = 1 or [AAA]TYPE = 2"
    /// ```
    ///
    /// ```src,expect_diagnostic
    /// Local File TABLEA [AAA]
    /// Filter [AAA] Where [AAA]CODE = 1 or [AAA]TYPE = 2
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Local Char FILTERA(200)
    /// FILTERA = " and ([AAA]CODE = 1 or [AAA]TYPE = 2)"
    /// ```
    ///
    pub NoUnbracketedOr {
        version: "next",
        name: "noUnbracketedOr",
        language: "l4g",
        recommended: true,
        severity: Severity::Warning,
    }
}

declare_node_union! {
    pub AnyOrSite = L4gAssignmentStatement | L4gWhereClause
}

/// Which of the two shapes was found.
pub enum UnbracketedOr {
    /// An `or` after an `and` in a condition string.
    InString(TextRange),
    /// An `or` joining tests on different fields.
    InWhere(TextRange),
}

impl Rule for NoUnbracketedOr {
    type Query = Ast<L4gRoot>;
    type State = UnbracketedOr;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let root = ctx.query();
        let sql_variables = sql_variables(root);
        root.syntax()
            .descendants()
            .filter_map(AnyOrSite::cast)
            .filter_map(|site| match site {
                AnyOrSite::L4gAssignmentStatement(assignment) => {
                    let AnyL4gExpression::L4gNameReference(target) = assignment.target().ok()?
                    else {
                        return None;
                    };
                    let name = normalize_name(target.value_token().ok()?.text_trimmed());
                    let in_string = assignment
                        .syntax()
                        .descendants()
                        .filter_map(L4gStringLiteralExpression::cast)
                        .filter_map(|literal| literal.value())
                        .any(|value| {
                            let parts = split_top_or(&value);
                            parts.len() > 1 && contains_word(parts[0], "and")
                        });
                    (in_string && !sql_variables.contains(&name))
                        .then(|| UnbracketedOr::InString(assignment.syntax().text_trimmed_range()))
                }
                AnyOrSite::L4gWhereClause(clause) => {
                    let condition = clause.condition().ok()?;
                    (condition_fields(&condition).len() > 1)
                        .then(|| UnbracketedOr::InWhere(clause.syntax().text_trimmed_range()))
                }
            })
            .collect()
    }

    fn diagnostic(_: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        let range = match state {
            UnbracketedOr::InString(range) | UnbracketedOr::InWhere(range) => *range,
        };
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                range,
                match state {
                    UnbracketedOr::InString(_) => markup! {
                        "This condition string has an "<Emphasis>"or"</Emphasis>" after an "<Emphasis>"and"</Emphasis>" that is not grouped."
                    },
                    UnbracketedOr::InWhere(_) => markup! {
                        "This "<Emphasis>"or"</Emphasis>" joins tests on different fields without parentheses."
                    },
                },
            )
            .note(markup! {
                "An ungrouped "<Emphasis>"or"</Emphasis>" mixes key and non-key tests, so the index cannot narrow the read."
            })
            .note(markup! {
                "Group the "<Emphasis>"or"</Emphasis>" with parentheses and keep the key test in its own "<Emphasis>"and"</Emphasis>" branch."
            }),
        )
    }
}

/// The variables that hold SQL text: the value of every `Sql` clause that names a variable.
fn sql_variables(root: &L4gRoot) -> FxHashSet<String> {
    root.syntax()
        .descendants()
        .filter_map(L4gSqlClause::cast)
        .filter_map(|clause| match clause.value().ok()? {
            AnyL4gExpression::L4gNameReference(name) => {
                Some(normalize_name(name.value_token().ok()?.text_trimmed()))
            }
            _ => None,
        })
        .collect()
}

/// The fields tested by an `or` outside parentheses, one per branch, when there is more than one distinct field.
/// Returns an empty list when the condition has no such `or`.
fn condition_fields(condition: &AnyL4gExpression) -> Vec<String> {
    let mut depth = 0usize;
    // Start offsets of the branches, split at an `or` outside parentheses.
    let mut branches: Vec<(biome_rowan::TextSize, Option<String>)> = Vec::new();
    let fields: Vec<L4gFieldReference> = condition
        .syntax()
        .descendants()
        .filter_map(L4gFieldReference::cast)
        .collect();
    let first = condition.syntax().text_trimmed_range().start();
    branches.push((first, None));
    for token in condition.syntax().descendants_tokens(Direction::Next) {
        match token.kind() {
            L4gSyntaxKind::L_PAREN => depth += 1,
            L4gSyntaxKind::R_PAREN => depth = depth.saturating_sub(1),
            L4gSyntaxKind::OR_KW if depth == 0 => {
                branches.push((token.text_trimmed_range().end(), None));
            }
            _ => {}
        }
    }
    if branches.len() < 2 {
        return Vec::new();
    }
    for index in 0..branches.len() {
        let start = branches[index].0;
        let end = branches.get(index + 1).map(|b| b.0);
        branches[index].1 = fields
            .iter()
            .find(|f| {
                let at = f.syntax().text_trimmed_range().start();
                at >= start && end.is_none_or(|end| at < end)
            })
            .and_then(|f| f.field_name());
    }
    let mut distinct: Vec<String> = Vec::new();
    for field in branches.into_iter().filter_map(|b| b.1) {
        if !distinct.contains(&field) {
            distinct.push(field);
        }
    }
    distinct
}

/// Splits `text` at each `or` word outside parentheses.
fn split_top_or(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut last = 0;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'(' => depth += 1,
            b')' => depth = depth.saturating_sub(1),
            _ if depth == 0
                && bytes[i..].len() >= 2
                && bytes[i..i + 2].eq_ignore_ascii_case(b"or")
                && (i == 0 || !is_word(bytes[i - 1]))
                && (i + 2 == bytes.len() || !is_word(bytes[i + 2])) =>
            {
                parts.push(&text[last..i]);
                i += 2;
                last = i;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    parts.push(&text[last..]);
    parts
}

/// `true` when `word` occurs in `text` as a whole word, without regard to case.
fn contains_word(text: &str, word: &str) -> bool {
    let bytes = text.as_bytes();
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    (0..bytes.len()).any(|i| {
        bytes
            .get(i..i + word.len())
            .is_some_and(|w| w.eq_ignore_ascii_case(word.as_bytes()))
            && (i == 0 || !is_word(bytes[i - 1]))
            && bytes.get(i + word.len()).is_none_or(|b| !is_word(*b))
    })
}
