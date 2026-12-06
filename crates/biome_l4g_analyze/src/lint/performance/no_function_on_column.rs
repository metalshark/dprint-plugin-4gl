use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;
use crate::utils::sql_findings;

declare_lint_rule! {
    /// Disallow a function on a column in `WHERE`.
    ///
    /// A function that wraps a column stops the index being used for the search. The rule reports `UPPER`, `LOWER`, `YEAR`, `MONTH`, `DAY`, `CONVERT`, `CAST`, `ISNULL`, `COALESCE`, `LEFT`, `RIGHT`, `SUBSTRING`, `LTRIM`, `RTRIM`, `DATEPART` and `DATEADD` applied to one column in the `WHERE` clause.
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
    /// QUERY = "select a from ORDERS where upper(b) = 'X'"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local Char QUERY(300)
    /// QUERY = "select a from ORDERS where b = 'X'"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    pub NoFunctionOnColumn {
        version: "next",
        name: "noFunctionOnColumn",
        language: "l4g",
        recommended: true,
        severity: Severity::Warning,
    }
}

impl Rule for NoFunctionOnColumn {
    type Query = Semantic<L4gRoot>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        sql_findings(ctx.model(), |_, view| view.function_on_column_in_where())
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This WHERE clause applies a function to a column."
                },
            )
            .note(markup! {
                "The column is wrapped, so the index is not used."
            })
            .note(markup! {
                "Compare the column directly, and move the function to the value side."
            }),
        )
    }
}
