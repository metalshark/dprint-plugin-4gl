use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;
use crate::utils::sql_findings;

declare_lint_rule! {
    /// Disallow `NOT IN` with a subquery.
    ///
    /// `NOT IN` returns no rows when the subquery yields a `NULL`, and it is often slow. The rule reports `NOT IN (SELECT`.
    ///
    /// The SQL text is assembled from the literal pieces of the `Execsql` or `For ... Sql` statement and, when it names a variable, every assignment to that variable before the statement in the same unit, from the last one that sets it afresh, with a placeholder for every variable piece. It is read from tokens, not from a SQL parser: words in strings and comments are not keywords.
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
    /// QUERY = "select a from ORDERS where b not in (select b from LINES)"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local Char QUERY(300)
    /// QUERY = "select a from ORDERS where b in (1, 2)"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    pub NoNotInSubquery {
        version: "next",
        name: "noNotInSubquery",
        language: "l4g",
        recommended: true,
        severity: Severity::Warning,
    }
}

impl Rule for NoNotInSubquery {
    type Query = Semantic<L4gRoot>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        sql_findings(ctx.model(), |_, view| view.not_in_subquery())
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This SQL text uses NOT IN with a subquery."
                },
            )
            .note(markup! {
                "A NULL in the subquery makes the result empty."
            })
            .note(markup! {
                "Use NOT EXISTS, or a LEFT JOIN with IS NULL."
            }),
        )
    }
}
