use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::{L4gRoot, L4gSyntaxKind};
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;

/// How many statements after a write the rule looks at for a test of `fstat`.
const WINDOW: usize = 3;

declare_lint_rule! {
    /// Require `fstat` to be tested after a write.
    ///
    /// A failed `Write`, `Rewrite`, `Delete` or `Update` sets `fstat`. Without a test the script carries on as if the
    /// write had worked. Test `fstat` straight after the write and handle the failure.
    ///
    /// The rule accepts a test of `fstat` in any of the next 3 statements of the same subprogram. A write inside a
    /// `While` or `Repeat` loop whose own condition names `fstat` is a retry loop and is not reported.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE
    /// Local File ORDER [ORD]
    /// Local Char TEXT(20)
    /// Write [ORD]
    /// TEXT = "a"
    /// TEXT = "b"
    /// TEXT = "c"
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local File ORDER [ORD]
    /// Write [ORD]
    /// If fstat
    ///   Return
    /// Endif
    /// End
    /// ```
    ///
    pub UseFstatAfterWrite {
        version: "next",
        name: "useFstatAfterWrite",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

impl Rule for UseFstatAfterWrite {
    type Query = Semantic<L4gRoot>;
    type State = (TextRange, String);
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let flow = ctx.flow();
        let mut found = Vec::new();
        for (index, entry) in flow.entries.iter().enumerate() {
            if !flow.writes_table(index) {
                continue;
            }
            let retry_loop = flow.ancestors(index).any(|a| {
                matches!(
                    flow.entries[a].kind,
                    L4gSyntaxKind::L4G_WHILE_STATEMENT | L4gSyntaxKind::L4G_REPEAT_STATEMENT
                ) && flow.entries[a].mentions_fstat
            });
            if retry_loop {
                continue;
            }
            let mut tested = false;
            for other in flow.entries.iter().skip(index + 1).take(WINDOW) {
                if other.unit != entry.unit {
                    break;
                }
                if other.mentions_fstat {
                    tested = true;
                    break;
                }
            }
            if !tested {
                let verb = flow
                    .table_accesses(index, biome_l4g_syntax::syntax_ext::L4gTableAccess::Write)
                    .next()
                    .map_or_else(String::new, |t| t.verb.clone());
                found.push((entry.range, verb));
            }
        }
        found.into_boxed_slice()
    }

    fn diagnostic(_: &RuleContext<Self>, (range, verb): &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "No test of "<Emphasis>"fstat"</Emphasis>" after this "<Emphasis>{verb}</Emphasis>"."
                },
            )
            .note(markup! {
                "A failed write sets "<Emphasis>"fstat"</Emphasis>"; without a test the script carries on as if it had worked."
            })
            .note(markup! {
                "Test "<Emphasis>"fstat"</Emphasis>" straight after the write and handle the failure."
            }),
        )
    }
}
