use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;
use crate::utils::sql_findings;

declare_lint_rule! {
    /// Disallow `SELECT *`.
    ///
    /// `SELECT *` reads every column, including columns added later, and breaks when the column list changes. The rule reports `SELECT *`, `SELECT TOP n *` and `SELECT TOP (expression) *`.
    ///
    /// There is no fix.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE
    /// Local Char QUERY(300)
    /// QUERY = "select * from ORDERS where b = 1"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local Char QUERY(300)
    /// QUERY = "select a from ORDERS where b = 1"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    pub NoSqlSelectStar {
        version: "next",
        name: "noSqlSelectStar",
        language: "l4g",
        recommended: true,
        severity: Severity::Warning,
    }
}

impl Rule for NoSqlSelectStar {
    type Query = Semantic<L4gRoot>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        sql_findings(ctx.model(), |_, view| view.select_star())
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This SQL text uses SELECT *."
                },
            )
            .note(markup! {
                "SELECT * reads every column, including columns added later."
            })
            .note(markup! {
                "Name the columns the caller needs."
            }),
        )
    }
}
