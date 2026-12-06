use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_l4g_syntax::L4gSyntaxKind;
use biome_l4g_syntax::syntax_ext::L4gDatabaseVerb;
use biome_rowan::TextRange;
use std::collections::HashMap;

use crate::services::semantic::Semantic;

/// The commands that release a file, a log or a buffer.
const CLEANUP_COMMANDS: &[&str] = &[
    "delfile",
    "kill",
    "close",
    "logicclose",
    "closelog",
    "flush",
];

declare_lint_rule! {
    /// Disallow cleanup that can never run.
    ///
    /// Cleanup placed after an unconditional `End` or `Return` in the same block is unreachable: the file, the log or the
    /// transaction is left open. Move the cleanup before the exit, or into a label that the exit reaches.
    ///
    /// The cleanup statements are `Delfile`, `Kill`, `Close`, `Logicclose`, `Closelog`, `Flush`, `Commit` and `Rollback`.
    /// A label or the start of a subprogram ends the unreachable stretch. Other unreachable statements are reported by
    /// `noDeadCode`.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE
    /// Local Char TEXT(10)
    /// TEXT = "a"
    /// Return
    /// Delfile TEXT
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local Char TEXT(10)
    /// TEXT = "a"
    /// Delfile TEXT
    /// Return
    /// End
    /// ```
    ///
    pub NoUnreachableCleanup {
        version: "next",
        name: "noUnreachableCleanup",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

impl Rule for NoUnreachableCleanup {
    type Query = Semantic<L4gRoot>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let flow = ctx.flow();
        // The blocks (a statement list of the script, a unit body, a clause body) that already ended in an exit.
        let mut dead: HashMap<Option<usize>, bool> = HashMap::new();
        let mut found = Vec::new();
        for (index, entry) in flow.entries.iter().enumerate() {
            let block = entry.parent;
            if matches!(
                entry.kind,
                L4gSyntaxKind::L4G_LABEL_STATEMENT | L4gSyntaxKind::L4G_SUBPROG_STATEMENT
            ) {
                dead.insert(block, false);
            }
            if *dead.get(&block).unwrap_or(&false) {
                let cleanup = flow
                    .command_verb(index)
                    .is_some_and(|v| CLEANUP_COMMANDS.contains(&v))
                    || matches!(
                        flow.transaction_verb(index),
                        Some(L4gDatabaseVerb::Commit | L4gDatabaseVerb::Rollback)
                    );
                if cleanup {
                    found.push(entry.range);
                }
            } else if matches!(
                entry.kind,
                L4gSyntaxKind::L4G_RETURN_STATEMENT | L4gSyntaxKind::L4G_END_STATEMENT
            ) {
                dead.insert(block, true);
            }
        }
        found.into_boxed_slice()
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This cleanup can never run."
                },
            )
            .note(markup! {
                "It follows an "<Emphasis>"End"</Emphasis>" or a "<Emphasis>"Return"</Emphasis>" in the same block, so the file, the lock or the transaction is left open."
            })
            .note(markup! {
                "Move the cleanup before the exit, or into a label that the exit reaches."
            }),
        )
    }
}
