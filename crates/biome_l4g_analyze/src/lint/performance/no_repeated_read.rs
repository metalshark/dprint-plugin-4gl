use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_l4g_syntax::syntax_ext::L4gTableAccess;
use biome_rowan::{Direction, TextRange};
use std::collections::HashMap;

use crate::services::semantic::Semantic;

pub struct RepeatedRead {
    range: TextRange,
    first: TextRange,
}

declare_lint_rule! {
    /// Disallow reading the same record twice in one subprogram.
    ///
    /// Reading the same record twice costs a second I/O; the first result can be kept. Read once, keep the fields in a
    /// local, and reuse them.
    ///
    /// The rule compares the text of each `Read` and `Readlock` in a subprogram, ignoring case, spaces and
    /// comments. It does not check whether a write or a change of the key lies between the two
    /// reads.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE
    /// Local File ORDER [ORD]
    /// Read [ORD]CODE = "a"
    /// Read [ORD]CODE = "a"
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local File ORDER [ORD]
    /// Read [ORD]CODE = "a"
    /// Read [ORD]CODE = "b"
    /// End
    /// ```
    ///
    pub NoRepeatedRead {
        version: "next",
        name: "noRepeatedRead",
        language: "l4g",
        recommended: false,
        severity: Severity::Warning,
    }
}

impl Rule for NoRepeatedRead {
    type Query = Semantic<L4gRoot>;
    type State = RepeatedRead;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let flow = ctx.flow();
        let mut seen: HashMap<(usize, String), TextRange> = HashMap::new();
        let mut found = Vec::new();
        for (index, entry) in flow.entries.iter().enumerate() {
            let is_read = flow
                .table_accesses(index, L4gTableAccess::Read)
                .any(|t| matches!(t.verb.as_str(), "read" | "readlock"));
            if !is_read {
                continue;
            }
            let mut text = String::new();
            for token in entry.node.descendants_tokens(Direction::Next) {
                text.push_str(&token.text_trimmed().to_ascii_uppercase());
            }
            match seen.get(&(entry.unit, text.clone())) {
                Some(first) => found.push(RepeatedRead {
                    range: entry.range,
                    first: *first,
                }),
                None => {
                    seen.insert((entry.unit, text), entry.range);
                }
            }
        }
        found.into_boxed_slice()
    }

    fn diagnostic(_: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                state.range,
                markup! {
                    "This read repeats an earlier read in the same subprogram."
                },
            )
            .detail(
                state.first,
                markup! {
                    "The same read is here."
                },
            )
            .note(markup! {
                "Reading the same record twice costs a second I/O."
            })
            .note(markup! {
                "Read once, keep the fields in a local, and reuse them."
            }),
        )
    }
}
