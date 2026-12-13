use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;
use crate::utils::sql_findings;

declare_lint_rule! {
    /// Disallow a read with no row limit and no `WHERE`.
    ///
    /// A read with no condition and no row limit returns the whole table to the caller. The rule reports a `SELECT` statement whose outer query has neither.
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
    /// QUERY = "select a from ORDERS"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local Char QUERY(300)
    /// QUERY = "select top 10 a from ORDERS"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    pub NoOpenEndedRead {
        version: "next",
        name: "noOpenEndedRead",
        language: "l4g",
        recommended: true,
        severity: Severity::Warning,
    }
}

impl Rule for NoOpenEndedRead {
    type Query = Semantic<L4gRoot>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        sql_findings(ctx.model(), |_, view| view.open_ended_read())
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This read has no row limit and no WHERE."
                },
            )
            .note(markup! {
                "The whole table can be returned."
            })
            .note(markup! {
                "Filter the rows or use a row limit supported by the selected database."
            }),
        )
    }
}
