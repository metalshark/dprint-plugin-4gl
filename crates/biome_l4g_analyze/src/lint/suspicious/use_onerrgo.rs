use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::syntax_ext::L4gTableAccess;
use biome_l4g_syntax::{L4gOnErrorStatement, L4gRoot, L4gSyntaxKind};
use biome_rowan::{AstNode, TextRange};

use crate::services::semantic::Semantic;

/// The file commands that write or remove a file.
const FILE_WRITES: &[&str] = &[
    "wrseq",
    "putseq",
    "writeb",
    "delfile",
    "movfile",
    "renamefile",
    "copfile",
];

/// How many statements the diagnostic points at besides the first.
const DETAILS: usize = 8;

pub struct Unhandled {
    unit: Option<String>,
    ranges: Vec<TextRange>,
}

declare_lint_rule! {
    /// Require an `Onerrgo` handler in a script that writes.
    ///
    /// Without an `Onerrgo` a failed write stops the script or leaves a partial result. Declare a handler
    /// that logs the error and returns or rolls back.
    ///
    /// The rule counts a table write, a SQL write run by `Execsql` and a file write (`Wrseq`, `Putseq`, `Writeb`,
    /// `Delfile`, `Movfile`, `Renamefile`, `Copfile`) as a statement that can fail; a call is not counted, because the
    /// callee may trap its own errors. It reports once per subprogram, at the first of them, and only when the script
    /// has no `Onerrgo` at all.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE
    /// Local File ORDER [ORD]
    /// Write [ORD]
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local File ORDER [ORD]
    /// Onerrgo $FAILED
    /// Write [ORD]
    /// Return
    /// $FAILED
    /// Return
    /// End
    /// ```
    ///
    pub UseOnerrgo {
        version: "next",
        name: "useOnerrgo",
        language: "l4g",
        recommended: true,
        severity: Severity::Warning,
    }
}

impl Rule for UseOnerrgo {
    type Query = Semantic<L4gRoot>;
    type State = Unhandled;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let flow = ctx.flow();
        let has_handler = flow.entries.iter().any(|entry| {
            entry.kind == L4gSyntaxKind::L4G_ON_ERROR_STATEMENT
                && L4gOnErrorStatement::cast_ref(&entry.node)
                    .and_then(|s| s.keyword().ok())
                    .is_some_and(|k| k.text_trimmed().eq_ignore_ascii_case("onerrgo"))
        });
        if has_handler {
            return Box::default();
        }
        let mut found: Vec<Unhandled> = Vec::new();
        let mut unit_slot: Vec<Option<usize>> = vec![None; flow.unit_names.len()];
        for (index, entry) in flow.entries.iter().enumerate() {
            let can_fail = flow
                .table_accesses(index, L4gTableAccess::Write)
                .next()
                .is_some()
                || flow.execsql_writes(index)
                || flow
                    .command_verb(index)
                    .is_some_and(|v| FILE_WRITES.contains(&v));
            if !can_fail {
                continue;
            }
            let slot = *unit_slot[entry.unit].get_or_insert_with(|| {
                found.push(Unhandled {
                    unit: flow.unit_names[entry.unit].clone(),
                    ranges: Vec::new(),
                });
                found.len() - 1
            });
            found[slot].ranges.push(entry.range);
        }
        found.into_boxed_slice()
    }

    fn diagnostic(_: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        let count = state.ranges.len();
        let place = state.unit.as_deref().unwrap_or("the main body");
        let mut diagnostic = RuleDiagnostic::new(
            rule_category!(),
            state.ranges[0],
            markup! {
                {count}" write with no "<Emphasis>"Onerrgo"</Emphasis>" handler in "<Emphasis>{place}</Emphasis>"."
            },
        );
        for range in state.ranges.iter().skip(1).take(DETAILS) {
            diagnostic = diagnostic.detail(
                *range,
                markup! {
                    "Another statement that can fail."
                },
            );
        }
        Some(
            diagnostic
                .note(markup! {
                    "The script declares no "<Emphasis>"Onerrgo"</Emphasis>", so a failure is not trapped."
                })
                .note(markup! {
                    "Declare a handler that logs the error and returns or rolls back."
                }),
        )
    }
}
