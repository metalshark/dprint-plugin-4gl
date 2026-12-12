use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::syntax_ext::{L4gDatabaseVerb, L4gTableAccess, normalize_name};
use biome_l4g_syntax::{
    L4gCallStatement, L4gLabelStatement, L4gOnErrorStatement, L4gRoot, L4gSyntaxKind,
};
use biome_rowan::{AstNode, TextRange};

use crate::flow::Flow;
use crate::services::semantic::Semantic;
use std::collections::BTreeMap;

/// The names a handler may assign a status to, as parts of a variable name (upper case).
const STATUS_NAME_PARTS: &[&str] = &["RET", "STAT", "RES", "ERR", "MESS", "MSG", "ZZ"];

/// The commands that tell the user or the log.
const REPORT_COMMANDS: &[&str] = &["infbox", "errbox", "askui", "callui"];

/// The commands that write the error to a file.
const FILE_WRITES: &[&str] = &["wrseq", "putseq", "writeb", "openo", "openio"];

pub struct Swallowed {
    handler: TextRange,
    label: String,
}

declare_lint_rule! {
    /// Disallow an error handler that swallows the error.
    ///
    /// A handler that only returns hides the failure: no log entry and no status reach the caller. Log the error with
    /// `ECR_TRACE` or a table write, roll back if a transaction is open, and return a status the caller can test.
    ///
    /// The rule reads the statements of the handler's label up to its `Return`, and accepts any of: a call to
    /// `ECR_TRACE`, a table write, a file write, a `Rollback`, a message command (`Infbox`, `Errbox`, `Askui`,
    /// `Callui`), or an assignment to a variable whose name carries `RET`, `STAT`, `RES`, `ERR`, `MESS`, `MSG` or `ZZ`.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE
    /// Local Integer COUNT
    /// Onerrgo $FAILED
    /// COUNT = 1
    /// Return
    /// $FAILED
    /// Return
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local Integer COUNT
    /// Onerrgo $FAILED
    /// COUNT = 1
    /// Return
    /// $FAILED
    /// Call ECR_TRACE("failed", 1) From GESECRAN
    /// Return
    /// End
    /// ```
    ///
    pub NoSwallowedError {
        version: "next",
        name: "noSwallowedError",
        language: "l4g",
        recommended: true,
        severity: Severity::Warning,
    }
}

impl Rule for NoSwallowedError {
    type Query = Semantic<L4gRoot>;
    type State = Swallowed;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let flow = ctx.flow();
        let mut found = Vec::new();
        let mut labels = None;
        for entry in &flow.entries {
            let Some(handler) = L4gOnErrorStatement::cast_ref(&entry.node) else {
                continue;
            };
            let is_error = handler
                .keyword()
                .is_ok_and(|k| k.text_trimmed().eq_ignore_ascii_case("onerrgo"));
            let Some(label) = handler
                .target()
                .and_then(|t| t.name_text())
                .filter(|_| is_error)
            else {
                continue;
            };
            // Build the index only for scripts with handlers. As in a source-order search,
            // the first matching label in the same program unit wins.
            let index = labels.get_or_insert_with(|| {
                let mut index = BTreeMap::new();
                for (i, candidate) in flow.entries.iter().enumerate() {
                    if let Some(token) = L4gLabelStatement::cast_ref(&candidate.node)
                        .and_then(|l| l.label().ok())
                        .and_then(|l| l.value_token().ok())
                    {
                        index
                            .entry((candidate.unit, normalize_name(token.text_trimmed())))
                            .or_insert((i, None));
                    }
                }
                index
            });
            let key = (entry.unit, label);
            let Some((start, reports)) = index.get_mut(&key) else {
                continue;
            };
            let (_, label) = key;
            // Several handlers can refer to the same label. Inspect its body once.
            if !*reports.get_or_insert_with(|| reports_error(flow, *start)) {
                found.push(Swallowed {
                    handler: entry.range,
                    label,
                });
            }
        }
        found.into_boxed_slice()
    }

    fn diagnostic(_: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                state.handler,
                markup! {
                    "The error handler "<Emphasis>{&state.label}</Emphasis>" swallows the error."
                },
            )
            .note(markup! {
                "It has no "<Emphasis>"ECR_TRACE"</Emphasis>", file or table write, rollback or status before its "<Emphasis>"Return"</Emphasis>"."
            })
            .note(markup! {
                "Log the error, roll back if a transaction is open, and return a status the caller can test."
            }),
        )
    }
}

fn reports_error(flow: &Flow, start: usize) -> bool {
    for next in start + 1..flow.entries.len() {
        let other = &flow.entries[next];
        if other.unit != flow.entries[start].unit
            || matches!(
                other.kind,
                L4gSyntaxKind::L4G_LABEL_STATEMENT | L4gSyntaxKind::L4G_SUBPROG_STATEMENT
            )
        {
            break;
        }
        let trace = L4gCallStatement::cast_ref(&other.node)
            .and_then(|c| c.name_text())
            .is_some_and(|n| n.eq_ignore_ascii_case("ECR_TRACE"));
        let verb = flow.command_verb(next);
        if trace
            || flow
                .table_accesses(next, L4gTableAccess::Write)
                .next()
                .is_some()
            || verb.is_some_and(|v| FILE_WRITES.contains(&v) || REPORT_COMMANDS.contains(&v))
            || other
                .names
                .iter()
                .any(|n| REPORT_COMMANDS.iter().any(|c| c.eq_ignore_ascii_case(n)))
            || flow.transaction_verb(next) == Some(L4gDatabaseVerb::Rollback)
            || flow
                .assigned_variable(next)
                .is_some_and(|name| STATUS_NAME_PARTS.iter().any(|part| name.contains(part)))
        {
            return true;
        }
        if other.kind == L4gSyntaxKind::L4G_RETURN_STATEMENT {
            break;
        }
    }
    false
}
