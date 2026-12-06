use crate::sql_checks::{SqlView, Unassembled};
use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_semantic::events::ExecsqlKind;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;

declare_lint_rule! {
    /// Disallow SQL text that the tokeniser could not assemble.
    ///
    /// The other SQL rules read the assembled text of an `Execsql` statement. When that text is empty, holds no SQL word,
    /// or has a string, comment, bracketed name or parenthesis that is not closed, they read it with less certainty. The
    /// rule reports those statements.
    ///
    /// The SQL text is assembled from the literal pieces of the statement and, when it names a variable, every
    /// assignment to that variable before the statement in the same unit, from the last one that sets it afresh, with a placeholder for every variable piece. Biome has no T-SQL parser:
    /// the rule does not check that the text is valid T-SQL, only that it can be read as tokens. Text that is balanced
    /// but not valid SQL is not reported. A `For ... Sql` loop is not checked.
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
    /// QUERY = "select a from ORDERS where (b = 1"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local Char QUERY(300)
    /// QUERY = "select a from ORDERS where (b = 1)"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    pub NoUnassembledSql {
        version: "next",
        name: "noUnassembledSql",
        language: "l4g",
        recommended: true,
        severity: Severity::Warning,
    }
}

impl Rule for NoUnassembledSql {
    type Query = Semantic<L4gRoot>;
    type State = (TextRange, Unassembled);
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        ctx.model()
            .sql_statements()
            .iter()
            .filter(|s| s.kind == ExecsqlKind::Execsql)
            .filter_map(|s| {
                SqlView::new(&s.text, &s.tokens)
                    .unassembled(&s.tokens)
                    .map(|reason| (s.range, reason))
            })
            .collect()
    }

    fn diagnostic(_: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        let (range, reason) = state;
        let detail = match reason {
            Unassembled::Empty => {
                "No SQL text was found: the variable is never assigned in this script, or it is a parameter."
            }
            Unassembled::NoWords => {
                "The text holds only variable pieces and punctuation, so no SQL word was found."
            }
            Unassembled::Unbalanced => {
                "A string, comment, bracketed name or parenthesis in the text is not closed."
            }
        };
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "The SQL text of this statement could not be assembled."
                },
            )
            .note(markup! { {detail} })
            .note(markup! {
                "The other SQL rules read this statement with less certainty. Build the text from literal SQL and variables joined with +, and close every string and parenthesis."
            }),
        )
    }
}
