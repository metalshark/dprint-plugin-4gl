use biome_analyze::{Ast, Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::{AnyL4gExpression, L4gCallExpression};
use biome_rowan::{AstNode, AstSeparatedList, TextRange};
use regex::Regex;
use std::sync::LazyLock;

/// A fixed reference to a function of a script: `SCRIPT.FUNCTION`.
static SCRIPT_REFERENCE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9_]+\.[A-Za-z0-9_.]+$").unwrap());

declare_lint_rule! {
    /// Disallow `evalue` on text that is built at run time.
    ///
    /// `evalue` evaluates a string as a 4GL expression. When the string is joined from values that a caller chose, the
    /// caller can rewrite the expression.
    ///
    /// A call whose only argument is a fixed `SCRIPT.FUNCTION` string is allowed.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SHOW(CODE)
    /// Value Char CODE
    /// Local Char RESULT(200)
    /// RESULT = evalue("[ABC]NUM = '" + CODE + "'")
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SHOW(CODE)
    /// Value Char CODE
    /// Local Char RESULT(200)
    /// RESULT = evalue("SCRIPTA.FUNCA")
    /// End
    /// ```
    ///
    pub NoDynamicEvalue {
        version: "next",
        name: "noDynamicEvalue",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

impl Rule for NoDynamicEvalue {
    type Query = Ast<L4gCallExpression>;
    type State = TextRange;
    type Signals = Option<Self::State>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let call = ctx.query();
        let AnyL4gExpression::L4gNameReference(callee) = call.callee().ok()? else {
            return None;
        };
        if !callee
            .value_token()
            .ok()?
            .text_trimmed()
            .eq_ignore_ascii_case("evalue")
        {
            return None;
        }
        let arguments = call.arguments().ok()?.arguments();
        if arguments.len() == 1
            && let Some(AnyL4gExpression::L4gStringLiteralExpression(literal)) =
                arguments.first().and_then(Result::ok)
            && literal
                .value()
                .is_some_and(|value| SCRIPT_REFERENCE.is_match(&value))
        {
            return None;
        }
        Some(call.syntax().text_trimmed_range())
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This "<Emphasis>"evalue"</Emphasis>" call evaluates text that is built at run time."
                },
            )
            .note(markup! {
                "A value joined into the text can rewrite the expression that runs."
            })
            .note(markup! {
                "Name the variables in a fixed expression, call the function with "<Emphasis>"func"</Emphasis>", or check the value for quotes and operators first."
            }),
        )
    }
}
