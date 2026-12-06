use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;
use crate::utils::sql_findings;

declare_lint_rule! {
    /// Disallow `OR` between conditions on different columns.
    ///
    /// An `OR` between different columns usually needs two index reads or a scan. The rule reads the `WHERE` clause, splits it at each `OR` outside parentheses, and reports it when the parts test more than one column. A column is the word before the first operator of the part.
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
    /// QUERY = "select a from ORDERS where b = 1 or c = 2"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local Char QUERY(300)
    /// QUERY = "select a from ORDERS where b = 1 or b = 2"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    pub NoOrAcrossColumns {
        version: "next",
        name: "noOrAcrossColumns",
        language: "l4g",
        recommended: false,
        severity: Severity::Warning,
    }
}

impl Rule for NoOrAcrossColumns {
    type Query = Semantic<L4gRoot>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        sql_findings(ctx.model(), |_, view| view.or_across_columns())
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This WHERE clause joins conditions on different columns with OR."
                },
            )
            .note(markup! {
                "An OR between different columns usually needs two index reads or a scan."
            })
            .note(markup! {
                "Split the query into one per column, or use a UNION of two keyed reads."
            }),
        )
    }
}
