use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_l4g_syntax::syntax_ext::L4gTableAccess;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;

pub struct LoopRead {
    range: TextRange,
    verb: String,
    alias: Option<String>,
}

declare_lint_rule! {
    /// Disallow a keyed read inside a loop.
    ///
    /// A keyed `Read`, `Readlock` or `Look` on every pass of a `For`, `While` or `Repeat` loop repeats work that a `Link`
    /// or a sorted read would do once. Read the related table once before the loop, or use `Link` on the key of the loop
    /// record.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE
    /// Local File ORDER [ORD]
    /// Local Integer INDEX
    /// For INDEX = 1 To 3
    ///   Read [ORD]CODE = "a"
    /// Next
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local File ORDER [ORD]
    /// Read [ORD]CODE = "a"
    /// End
    /// ```
    ///
    pub NoReadInLoop {
        version: "next",
        name: "noReadInLoop",
        language: "l4g",
        recommended: false,
        severity: Severity::Warning,
    }
}

impl Rule for NoReadInLoop {
    type Query = Semantic<L4gRoot>;
    type State = LoopRead;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let flow = ctx.flow();
        let mut found = Vec::new();
        for (index, entry) in flow.entries.iter().enumerate() {
            if !flow.in_loop(index) {
                continue;
            }
            if let Some(read) = flow
                .table_accesses(index, L4gTableAccess::Read)
                .find(|t| matches!(t.verb.as_str(), "read" | "readlock" | "look"))
            {
                found.push(LoopRead {
                    range: entry.range,
                    verb: read.verb.clone(),
                    alias: read.alias.clone(),
                });
            }
        }
        found.into_boxed_slice()
    }

    fn diagnostic(_: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        let target = state.alias.as_deref().unwrap_or("a table");
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                state.range,
                markup! {
                    "This "<Emphasis>{&state.verb}</Emphasis>" of "<Emphasis>{target}</Emphasis>" runs on every pass of a loop."
                },
            )
            .note(markup! {
                "A "<Emphasis>"Link"</Emphasis>" or one read before the loop may avoid a read per pass."
            })
            .note(markup! {
                "Read the related table once before the loop, or use "<Emphasis>"Link"</Emphasis>" on the key of the loop record."
            }),
        )
    }
}
