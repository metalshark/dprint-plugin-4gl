use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;
use crate::utils::sql_findings;

declare_lint_rule! {
    /// Require a `WHERE` on `UPDATE` and `DELETE`.
    ///
    /// An `UPDATE` or `DELETE` without a `WHERE` changes every row of the table. The rule checks each semicolon-separated statement including one preceded by a common table expression for an outer `WHERE`.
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
    /// QUERY = "update ORDERS set a = 1"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local Char QUERY(300)
    /// QUERY = "update ORDERS set a = 1 where b = 2"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    pub UseWhereOnUpdateDelete {
        version: "next",
        name: "useWhereOnUpdateDelete",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

impl Rule for UseWhereOnUpdateDelete {
    type Query = Semantic<L4gRoot>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        sql_findings(ctx.model(), |_, view| view.update_or_delete_without_where())
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This UPDATE or DELETE has no WHERE."
                },
            )
            .note(markup! {
                "Every row of the table would change."
            })
            .note(markup! {
                "Add a WHERE on the key, and check the row count before the commit."
            }),
        )
    }
}
