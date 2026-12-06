use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_semantic::SemanticModel;
use biome_l4g_syntax::syntax_ext::L4gDatabaseVerb;
use biome_l4g_syntax::{
    AnyL4gExpression, L4gAssignmentStatement, L4gCallExpression, L4gDatabaseStatement,
    L4gForKeyHeader, L4gRoot,
};
use biome_rowan::{AstNode, AstSeparatedList, TextRange};
use regex::Regex;
use rustc_hash::FxHashSet;
use std::sync::LazyLock;

use crate::services::semantic::Semantic;
use crate::utils::{assignment_rhs, identifiers, string_literals};

/// Words in a string literal that make it read as a condition.
static CONDITION_TEXT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(where|and|or|like|between|instr|toupper|tolower)\b|=\s*'|>\s*0").unwrap()
});
static WHERE_WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bwhere\b").unwrap());
static EVALUE_CALL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bevalue\s*\(").unwrap());
static JOINED_LITERAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""\s*\+|\+\s*""#).unwrap());

declare_lint_rule! {
    /// Disallow a filter or `Where` condition that is built from input.
    ///
    /// A condition assembled from the input of the subprogram lets the caller change the selection. The rule reports two
    /// shapes:
    ///
    /// - an assignment to a variable that is later run by `evalue`, or whose string literals read as a condition (they hold
    ///   `where`, `and`, `or`, `like`, `between`, `instr`, `toupper`, `tolower`, an `=` before a quote, or `>` before a
    ///   zero), when the value reads input text;
    /// - a read statement or `For` loop whose `Where` joins a string literal to input with `+` (for a `For` loop, only a
    ///   `Where` that calls `evalue`).
    ///
    /// Input is a parameter of a program unit, and every variable assigned a value that reads input. A parameter declared
    /// `Date`, `Integer`, `Decimal` or another numeric or date type cannot carry a quote or an operator and does not count.
    /// A variable that holds the text of an `Execsql` is reported by `noSqlConcatenation`, not here.
    ///
    /// There is no fix.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog FINDIT(CODE)
    /// Value Char CODE
    /// Local Char CLAUSE(200)
    /// CLAUSE = " and CODE = '" + CODE + "'"
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog FINDIT(CODE)
    /// Value Char CODE
    /// Local Char CLAUSE(200)
    /// CLAUSE = " and CODE = 'FIXED'"
    /// End
    /// ```
    ///
    pub NoFilterFromInput {
        version: "next",
        name: "noFilterFromInput",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

/// What the rule found.
pub enum FilterFromInput {
    /// A variable that holds a condition is assigned input.
    Condition {
        range: TextRange,
        name: String,
        evaluated: bool,
    },
    /// A `Where` that joins input into a string.
    Where { range: TextRange },
}

impl Rule for NoFilterFromInput {
    type Query = Semantic<L4gRoot>;
    type State = FilterFromInput;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let model = ctx.model();
        let root = model.root();
        let sql_variables: FxHashSet<String> = model
            .sql_statements()
            .iter()
            .filter(|s| s.kind == biome_l4g_semantic::events::ExecsqlKind::Execsql)
            .filter_map(|s| s.variable.clone())
            .collect();
        let evaluated = evaluated_names(root);
        let mut found = Vec::new();
        for node in root.syntax().descendants() {
            if let Some(assignment) = L4gAssignmentStatement::cast_ref(&node) {
                if let Some(state) = condition(model, &assignment, &sql_variables, &evaluated) {
                    found.push(state);
                }
            } else if let Some(statement) = L4gDatabaseStatement::cast_ref(&node) {
                let is_table = statement
                    .verb_kind()
                    .is_some_and(|verb| !verb.is_transaction() && verb != L4gDatabaseVerb::Execsql);
                if is_table {
                    let text = node.text_trimmed().to_string();
                    if joins_input(model, &text, &WHERE_WORD) {
                        found.push(FilterFromInput::Where {
                            range: node.text_trimmed_range(),
                        });
                    }
                }
            } else if let Some(header) = L4gForKeyHeader::cast_ref(&node) {
                let text = node.text_trimmed().to_string();
                if joins_input(model, &text, &EVALUE_CALL) {
                    let start = node
                        .parent()
                        .map_or(node.text_trimmed_range().start(), |p| {
                            p.text_trimmed_range().start()
                        });
                    found.push(FilterFromInput::Where {
                        range: TextRange::new(start, header.syntax().text_trimmed_range().end()),
                    });
                }
            }
        }
        found.into_boxed_slice()
    }

    fn diagnostic(_: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            match state {
                FilterFromInput::Condition {
                    range,
                    name,
                    evaluated,
                } => RuleDiagnostic::new(
                    rule_category!(),
                    *range,
                    markup! {
                        "The condition text "<Emphasis>{name}</Emphasis>" is built from an input parameter."
                    },
                )
                .note(if *evaluated {
                    markup! { "The text is later run by evalue." }
                } else {
                    markup! { "A string literal that holds a condition is joined to input." }
                }),
                FilterFromInput::Where { range } => RuleDiagnostic::new(
                    rule_category!(),
                    *range,
                    markup! {
                        "This Where clause joins input into a string."
                    },
                )
                .note(markup! {
                    "The statement joins a parameter into its condition."
                }),
            }
            .note(markup! {
                "A condition assembled from input lets the caller change the selection."
            })
            .note(markup! {
                "Build the condition from fixed text and bind values through a validated list. Never join a caller value into a filter string."
            }),
        )
    }
}

/// The names passed alone to `evalue`: `evalue(NAME)`.
fn evaluated_names(root: &L4gRoot) -> FxHashSet<String> {
    let mut names = FxHashSet::default();
    for node in root.syntax().descendants() {
        let Some(call) = L4gCallExpression::cast_ref(&node) else {
            continue;
        };
        let Ok(AnyL4gExpression::L4gNameReference(callee)) = call.callee() else {
            continue;
        };
        let is_evalue = callee
            .value_token()
            .is_ok_and(|t| t.text_trimmed().eq_ignore_ascii_case("evalue"));
        let Ok(arguments) = call.arguments() else {
            continue;
        };
        let arguments = arguments.arguments();
        if is_evalue
            && arguments.len() == 1
            && let Some(Ok(AnyL4gExpression::L4gNameReference(argument))) = arguments.first()
            && let Ok(token) = argument.value_token()
        {
            names.insert(token.text_trimmed().to_ascii_uppercase());
        }
    }
    names
}

fn condition(
    model: &SemanticModel,
    assignment: &L4gAssignmentStatement,
    sql_variables: &FxHashSet<String>,
    evaluated: &FxHashSet<String>,
) -> Option<FilterFromInput> {
    let text = assignment.syntax().text_trimmed().to_string();
    if text.starts_with('[') {
        return None;
    }
    let name = assignment
        .syntax()
        .first_token()?
        .text_trimmed()
        .to_ascii_uppercase();
    if sql_variables.contains(&name) {
        return None;
    }
    let evaluated = evaluated.contains(&name);
    let literals = string_literals(assignment.syntax()).join(" ");
    if !(evaluated || CONDITION_TEXT.is_match(&literals)) {
        return None;
    }
    let reads_input = identifiers(assignment_rhs(&text))
        .iter()
        .any(|n| model.taint().is_marked_text(n));
    reads_input.then(|| FilterFromInput::Condition {
        range: assignment.syntax().text_trimmed_range(),
        name,
        evaluated,
    })
}

/// `true` when the text has the `needle`, joins a literal to something with `+`, and reads input text.
fn joins_input(model: &SemanticModel, text: &str, needle: &Regex) -> bool {
    needle.is_match(text)
        && JOINED_LITERAL.is_match(text)
        && identifiers(text)
            .iter()
            .any(|n| model.taint().is_marked_text(n))
}
