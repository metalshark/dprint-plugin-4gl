use biome_analyze::{Ast, Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::{
    AnyL4gExpression, L4gCaseStatement, L4gElsifClause, L4gIfStatement, L4gWhenClause,
};
use biome_rowan::{AstNode, AstSeparatedList, TextRange, declare_node_union};
use regex::Regex;
use std::sync::LazyLock;

use crate::utils::code_text;

/// A name that holds a menu, choice, option, action, selection, mode or type, compared with a number.
static MENU_COMPARISON: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b\w*(MEN|CHOI|OPT|ACT|SEL|MODE|TYPE)\w*\s*(?:=|<>|!=|<=|>=|<|>)\s*(\d+)\b")
        .unwrap()
});
static MENU_SUBJECT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(MEN|CHOI|OPT|ACT|SEL)").unwrap());

declare_lint_rule! {
    /// Disallow a menu value typed as a number in a condition.
    ///
    /// A menu number written into the code breaks when the menu changes. A named constant does not.
    ///
    /// The rule reports an `If` or `Elsif` condition that compares a name holding `MEN`, `CHOI`, `OPT`, `ACT`, `SEL`,
    /// `MODE` or `TYPE` with a number above 1, and a `When` branch that is a number above 1 in a `Case` on such a name.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Local Integer MENU
    /// If MENU = 3
    ///   MENU = 1
    /// Endif
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Local Integer MENU
    /// If MENU = 1
    ///   MENU = 0
    /// Endif
    /// ```
    ///
    pub NoMagicMenuNumber {
        version: "next",
        name: "noMagicMenuNumber",
        language: "l4g",
        recommended: false,
        severity: Severity::Information,
    }
}

declare_node_union! {
    pub AnyMenuSite = L4gIfStatement | L4gElsifClause | L4gWhenClause
}

impl Rule for NoMagicMenuNumber {
    type Query = Ast<AnyMenuSite>;
    type State = (TextRange, String);
    type Signals = Option<Self::State>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let site = ctx.query();
        match site {
            AnyMenuSite::L4gIfStatement(statement) => {
                let condition = statement.condition().ok()?;
                compared_number(&condition)
                    .map(|value| (condition.syntax().text_trimmed_range(), value))
            }
            AnyMenuSite::L4gElsifClause(clause) => {
                let condition = clause.condition().ok()?;
                compared_number(&condition)
                    .map(|value| (condition.syntax().text_trimmed_range(), value))
            }
            AnyMenuSite::L4gWhenClause(clause) => {
                let values = clause.values();
                let Some(AnyL4gExpression::L4gNumberLiteralExpression(number)) =
                    values.first().and_then(Result::ok)
                else {
                    return None;
                };
                if values.len() != 1 {
                    return None;
                }
                let text = number.value_token().ok()?.text_trimmed().to_string();
                if !text.bytes().all(|b| b.is_ascii_digit()) || text.parse::<u64>().ok()? <= 1 {
                    return None;
                }
                let case = clause
                    .syntax()
                    .ancestors()
                    .find_map(L4gCaseStatement::cast)?;
                let subject = code_text(case.subject().ok()?.syntax());
                MENU_SUBJECT
                    .is_match(&subject)
                    .then(|| (values.syntax().text_trimmed_range(), text))
            }
        }
    }

    fn diagnostic(_: &RuleContext<Self>, (range, value): &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "The menu value "<Emphasis>{value}</Emphasis>" is written as a number."
                },
            )
            .note(markup! {
                "A menu number typed into the code breaks when the menu changes."
            })
            .note(markup! {
                "Declare a named "<Emphasis>"Const"</Emphasis>" for the value and compare the name."
            }),
        )
    }
}

/// The number of the first menu comparison in `condition` when it is above 1.
fn compared_number(condition: &AnyL4gExpression) -> Option<String> {
    let text = code_text(condition.syntax());
    let found = MENU_COMPARISON.captures(&text)?.get(2)?;
    (found.as_str().parse::<u64>().ok()? > 1).then(|| found.as_str().to_string())
}
