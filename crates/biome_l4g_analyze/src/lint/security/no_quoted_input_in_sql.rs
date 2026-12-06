use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_semantic::assembly::SqlPieceKind;
use biome_l4g_semantic::events::ExecsqlKind;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;

declare_lint_rule! {
    /// Disallow input joined inside a quoted SQL value.
    ///
    /// A quote in the input closes the SQL literal, and the rest of the input runs as SQL. The rule reports a statement
    /// where a piece that reads input sits directly after or directly before a single quote of the assembled text.
    ///
    /// The rule is narrower than `noSqlConcatenation`, which reports every statement that is built from input, quoted or
    /// not. The piece next to the quote must itself read input: a statement with one quoted
    /// constant and one unquoted input is not reported here.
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
    pub NoQuotedInputInSql {
        version: "next",
        name: "noQuotedInputInSql",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

impl Rule for NoQuotedInputInSql {
    type Query = Semantic<L4gRoot>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        ctx.model()
            .sql_statements()
            .iter()
            .filter(|s| s.kind == ExecsqlKind::Execsql && s.marked)
            .filter(|s| {
                s.pieces.iter().any(|piece| {
                    if !piece.marked || !matches!(piece.kind, SqlPieceKind::Placeholder { .. }) {
                        return false;
                    }
                    let before = s.text[..piece.assembled.start].trim_end().ends_with('\'');
                    let after = s.text[piece.assembled.end..].trim_start().starts_with('\'');
                    before || after
                })
            })
            .map(|s| s.range)
            .collect()
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "Input is joined inside a quoted SQL value."
                },
            )
            .note(markup! {
                "A quote in the input would end the literal, and the rest of the input would run as SQL."
            })
            .note(markup! {
                "Bind the value as a parameter, or validate it to digits or an ISO date before it is joined."
            }),
        )
    }
}
