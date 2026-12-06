use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_l4g_syntax::syntax_ext::L4gDatabaseVerb;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;

declare_lint_rule! {
    /// Require a `Rollback` in a script that opens a transaction.
    ///
    /// A transaction with no `Rollback` leaves a failed write open or half done. Add a `Rollback` on each error path
    /// that follows a `Trbegin`.
    ///
    /// The rule reports the first `Trbegin` of a script that has no `Rollback` anywhere. It does not check that every
    /// error path rolls back.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE
    /// Local File ORDER [ORD]
    /// Trbegin [ORD]
    /// Write [ORD]
    /// Commit
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local File ORDER [ORD]
    /// Trbegin [ORD]
    /// Write [ORD]
    /// If fstat
    ///   Rollback
    ///   Return
    /// Endif
    /// Commit
    /// End
    /// ```
    ///
    pub UseRollbackOnTrbegin {
        version: "next",
        name: "useRollbackOnTrbegin",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

impl Rule for UseRollbackOnTrbegin {
    type Query = Semantic<L4gRoot>;
    type State = TextRange;
    type Signals = Option<Self::State>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let flow = ctx.flow();
        let mut first = None;
        for index in 0..flow.entries.len() {
            match flow.transaction_verb(index) {
                Some(L4gDatabaseVerb::Trbegin) => {
                    first.get_or_insert(flow.entries[index].range);
                }
                Some(L4gDatabaseVerb::Rollback) => return None,
                _ => {}
            }
        }
        first
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This "<Emphasis>"Trbegin"</Emphasis>" has no "<Emphasis>"Rollback"</Emphasis>" in the script."
                },
            )
            .note(markup! {
                "An error path can leave the transaction open or half done."
            })
            .note(markup! {
                "Add a "<Emphasis>"Rollback"</Emphasis>" on each error path that follows a "<Emphasis>"Trbegin"</Emphasis>"."
            }),
        )
    }
}
