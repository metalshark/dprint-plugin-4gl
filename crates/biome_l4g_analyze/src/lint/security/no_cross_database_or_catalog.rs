use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;
use crate::utils::sql_findings;

declare_lint_rule! {
    /// Disallow system catalogues and names in another database.
    ///
    /// Reads of a system catalogue or of another database reach beyond the folder and its rights. The rule reports a three-part name (`database.schema.table`), a `SYS.` name, `INFORMATION_SCHEMA` and `MASTER.DBO`.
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
    /// QUERY = "select a from db1.dbo.orders"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local Char QUERY(300)
    /// QUERY = "select a from ORDERS"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    pub NoCrossDatabaseOrCatalog {
        version: "next",
        name: "noCrossDatabaseOrCatalog",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

impl Rule for NoCrossDatabaseOrCatalog {
    type Query = Semantic<L4gRoot>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        sql_findings(ctx.model(), |_, view| view.catalog_or_cross_database())
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This SQL text reads a system catalogue or a table in another database."
                },
            )
            .note(markup! {
                "A three-part name or a system catalogue reaches beyond the tables of the folder."
            })
            .note(markup! {
                "Read only the tables of the folder. If the catalogue is needed, use a documented route instead."
            }),
        )
    }
}
