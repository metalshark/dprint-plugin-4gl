use crate::options::NoLongSqlStatementOptions;
use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_semantic::events::ExecsqlKind;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;

declare_lint_rule! {
    /// Disallow a very long SQL statement.
    ///
    /// A very long statement is hard to review and often hides a concatenated input. The rule reports an assembled text
    /// longer than the `maxLength` option, 1000 characters by default. Variable pieces count as the placeholder that
    /// stands in for them.
    ///
    /// The SQL text is assembled from the literal pieces of the statement and, when it names a variable, every
    /// assignment to that variable before the statement in the same unit, from the last one that sets it afresh. A `For ... Sql` loop is not checked.
    ///
    /// There is no fix.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```json,options
    /// {
    ///     "options": {
    ///         "maxLength": 30
    ///     }
    /// }
    /// ```
    ///
    /// ```src,expect_diagnostic,use_options
    /// Subprog SAMPLE
    /// Local Char QUERY(300)
    /// QUERY = "select a from ORDERS where b = 1 and c = 2"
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
    /// ## Options
    ///
    /// ### `maxLength`
    ///
    /// The longest assembled SQL text allowed, in characters. Defaults to 1000.
    ///
    pub NoLongSqlStatement {
        version: "next",
        name: "noLongSqlStatement",
        language: "l4g",
        recommended: false,
        severity: Severity::Information,
    }
}

impl Rule for NoLongSqlStatement {
    type Query = Semantic<L4gRoot>;
    type State = (TextRange, usize);
    type Signals = Box<[Self::State]>;
    type Options = NoLongSqlStatementOptions;

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let limit = ctx.options().max_length as usize;
        ctx.model()
            .sql_statements()
            .iter()
            .filter(|s| s.kind == ExecsqlKind::Execsql)
            .filter_map(|s| {
                let length = s.text.trim().chars().count();
                (length > limit).then_some((s.range, length))
            })
            .collect()
    }

    fn diagnostic(ctx: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        let (range, length) = state;
        let limit = ctx.options().max_length;
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This SQL statement is "{length}" characters long. The limit is "{limit}"."
                },
            )
            .note(markup! {
                "A very long statement is hard to review and often hides a concatenated input."
            })
            .note(markup! {
                "Split the statement into named parts, or move the logic into a view or a GraphQL query."
            }),
        )
    }
}
