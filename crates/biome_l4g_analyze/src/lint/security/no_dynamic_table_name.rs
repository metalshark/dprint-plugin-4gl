use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;
use crate::utils::sql_findings;

declare_lint_rule! {
    /// Disallow a table name that is built at run time.
    ///
    /// A table name taken from input lets the caller read any table the service user can see. The rule reports a SQL statement where a variable piece stands in the place of a table name, after `FROM`, `JOIN`, `UPDATE` or `INTO`.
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
    /// Subprog SAMPLE(NAME)
    /// Value Char NAME
    /// Local Char QUERY(300)
    /// QUERY = "select a from " + NAME
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE(NAME)
    /// Value Char NAME
    /// Local Char QUERY(300)
    /// QUERY = "select a from ORDERS"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    pub NoDynamicTableName {
        version: "next",
        name: "noDynamicTableName",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

impl Rule for NoDynamicTableName {
    type Query = Semantic<L4gRoot>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        sql_findings(ctx.model(), |_, view| view.dynamic_table_name())
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "The table name of this SQL statement is built at run time."
                },
            )
            .note(markup! {
                "A table name taken from input lets the caller read any table the service user can see."
            })
            .note(markup! {
                "Choose the table from a fixed list in code, never from the caller."
            }),
        )
    }
}
