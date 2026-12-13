use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;
use crate::utils::sql_findings;

declare_lint_rule! {
    /// Report Oracle-specific syntax.
    ///
    /// This optional portability check recognises Oracle functions, ROWNUM, CONNECT BY and alternative quoting.
    ///
    pub NoOracleOnlySyntax {
        version: "next",
        name: "noOracleOnlySyntax",
        language: "l4g",
        recommended: false,
        severity: Severity::Information,
    }
}

impl Rule for NoOracleOnlySyntax {
    type Query = Semantic<L4gRoot>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        sql_findings(ctx.model(), |_, view| view.oracle_only_syntax())
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This SQL text uses Oracle-specific syntax."
                },
            )
            .note(markup! {
                "Check the database selected by From before using this statement on SQL Server."
            }),
        )
    }
}
