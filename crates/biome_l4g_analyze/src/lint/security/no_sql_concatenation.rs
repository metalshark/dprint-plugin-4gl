use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_semantic::events::ExecsqlKind;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;
use crate::utils::marked_names;

declare_lint_rule! {
    /// Disallow input joined into SQL text.
    ///
    /// A parameter that is joined into the text of an `Execsql` statement runs as T-SQL with the rights of the database
    /// user. The rule reports a statement whose assembled text has a piece that reads an input of the subprogram, or a
    /// variable that holds one.
    ///
    /// Input is a parameter of a `Subprog`, `Funprog`, `Fmethod` or `Method`, and every variable that is assigned a value
    /// that reads input, to a fixed point. A parameter declared `Date`, `Datetime`, `Integer`, `Shortint`, `Tinyint`,
    /// `Decimal`, `Double`, `Float` or `Boolean` cannot carry a quote or an operator and does not count.
    ///
    /// The SQL text is assembled from the literal pieces of the statement and, when it names a variable, every
    /// assignment to that variable before the statement in the same unit, from the last one that sets it afresh, with a placeholder for every variable piece. A `For ... Sql` loop is
    /// not checked.
    ///
    /// There is no fix.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog FINDIT(CODE)
    /// Value Char CODE
    /// Local Char QUERY(300)
    /// QUERY = "select a from ORDERS where b = '" + CODE + "'"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog FINDIT(CODE)
    /// Value Char CODE
    /// Local Char QUERY(300)
    /// QUERY = "select a from ORDERS where b = 1"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    pub NoSqlConcatenation {
        version: "next",
        name: "noSqlConcatenation",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

impl Rule for NoSqlConcatenation {
    type Query = Semantic<L4gRoot>;
    type State = (TextRange, String);
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let model = ctx.model();
        model
            .sql_statements()
            .iter()
            .filter(|s| s.kind == ExecsqlKind::Execsql && s.marked)
            .map(|s| (s.range, marked_names(model, s).join(", ")))
            .collect()
    }

    fn diagnostic(_: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        let (range, names) = state;
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This SQL text is built from input ("<Emphasis>{names}</Emphasis>") and executed."
                },
            )
            .note(markup! {
                "A parameter joined into the SQL text runs as T-SQL with the rights of the database user."
            })
            .note(markup! {
                "Do not join the input into the SQL. Validate it strictly (a date pattern, a length, no quote) and reject anything else, or move the read to a GraphQL or REST route."
            }),
        )
    }
}
