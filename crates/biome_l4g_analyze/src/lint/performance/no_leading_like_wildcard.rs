use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;
use crate::utils::sql_findings;

declare_lint_rule! {
    /// Disallow `LIKE` with a leading wildcard.
    ///
    /// A pattern that starts with `%` cannot use an index range and scans the table. The rule reports `LIKE` followed by a string that starts with `%`.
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
    /// QUERY = "select a from ORDERS where b like '%X'"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local Char QUERY(300)
    /// QUERY = "select a from ORDERS where b like 'X%'"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    pub NoLeadingLikeWildcard {
        version: "next",
        name: "noLeadingLikeWildcard",
        language: "l4g",
        recommended: true,
        severity: Severity::Warning,
    }
}

impl Rule for NoLeadingLikeWildcard {
    type Query = Semantic<L4gRoot>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        sql_findings(ctx.model(), |_, view| view.leading_like_wildcard())
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This LIKE pattern starts with a wildcard."
                },
            )
            .note(markup! {
                "A leading wildcard scans the table."
            })
            .note(markup! {
                "Put the wildcard at the end, or search on a field that is anchored at the start."
            }),
        )
    }
}
