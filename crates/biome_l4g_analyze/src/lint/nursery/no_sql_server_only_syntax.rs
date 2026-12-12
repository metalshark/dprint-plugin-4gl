use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;
use crate::utils::sql_findings;

declare_lint_rule! {
    /// Report SQL Server-only syntax.
    ///
    /// The statement will not run on another database. The folder is on SQL Server, so this is a portability note only. The rule reports `TOP n`, `TOP (n)`, `GETDATE(`, `ISNULL(`, `NOLOCK`, `SCOPE_IDENTITY`, `TRY_CONVERT`, `IIF(`, a bracketed name and a `#` temporary table.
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
    /// QUERY = "select top 5 a from ORDERS with (nolock)"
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
    pub NoSqlServerOnlySyntax {
        version: "next",
        name: "noSqlServerOnlySyntax",
        language: "l4g",
        recommended: false,
        severity: Severity::Information,
    }
}

impl Rule for NoSqlServerOnlySyntax {
    type Query = Semantic<L4gRoot>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        sql_findings(ctx.model(), |_, view| view.server_only_syntax())
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This SQL text uses syntax that only SQL Server has."
                },
            )
            .note(markup! {
                "The statement uses T-SQL features another database may lack."
            })
            .note(markup! {
                "Keep it if the folder stays on SQL Server, and note the dependency in the source documentation."
            }),
        )
    }
}
