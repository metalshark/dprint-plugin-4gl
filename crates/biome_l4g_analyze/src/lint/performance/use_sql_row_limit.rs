use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;
use crate::utils::sql_findings;

declare_lint_rule! {
    /// Require a row limit with `ORDER BY`.
    ///
    /// Sorting an open-ended result sorts every row before the first is returned. The rule reports outer `ORDER BY` in a statement with no outer `TOP n`, `TOP (n)`, `FETCH NEXT` or `OFFSET`.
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
    /// QUERY = "select a from ORDERS where b = 1 order by a"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local Char QUERY(300)
    /// QUERY = "select top 10 a from ORDERS where b = 1 order by a"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    pub UseSqlRowLimit {
        version: "next",
        name: "useSqlRowLimit",
        language: "l4g",
        recommended: false,
        severity: Severity::Warning,
    }
}

impl Rule for UseSqlRowLimit {
    type Query = Semantic<L4gRoot>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        sql_findings(ctx.model(), |_, view| view.order_by_without_limit())
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This ORDER BY has no row limit."
                },
            )
            .note(markup! {
                "Every row is sorted before the first is returned."
            })
            .note(markup! {
                "Add TOP n, or OFFSET and FETCH, or drop the sort if the caller does not need it."
            }),
        )
    }
}
