use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;
use crate::utils::sql_findings;

declare_lint_rule! {
    /// Disallow `EXEC` and `sp_executesql` in SQL text.
    ///
    /// Dynamic execution inside SQL runs text the script did not check. The rule reports the words `EXEC`, `EXECUTE` and `SP_EXECUTESQL` in the assembled text, outside strings and comments.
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
    /// QUERY = "exec sp_who"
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
    pub NoSqlExec {
        version: "next",
        name: "noSqlExec",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

impl Rule for NoSqlExec {
    type Query = Semantic<L4gRoot>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        sql_findings(ctx.model(), |_, view| view.dynamic_execution())
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This SQL text runs EXEC or sp_executesql."
                },
            )
            .note(markup! {
                "Dynamic execution inside a SQL text runs text the script did not check."
            })
            .note(markup! {
                "Replace it with a parameterised statement, or a fixed stored procedure call with named arguments."
            }),
        )
    }
}
