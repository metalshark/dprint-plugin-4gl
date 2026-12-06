use crate::options::NoUnguardedTraceOptions;
use biome_analyze::{Ast, Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::{L4gCallStatement, L4gSyntaxKind};
use biome_rowan::{AstNode, TextRange};

declare_lint_rule! {
    /// Disallow a trace call that runs on every pass.
    ///
    /// A trace written with no test around it runs on every call and fills the trace folder. Put the call under an
    /// `If` that tests the debug switch, so that it writes only while tracing is on. A `Case` branch is not a debug
    /// switch, so a trace in a `When` is reported too.
    ///
    /// The name of the trace subprogram is the `traceCalls` option. It defaults to the vendor's `ECR_TRACE`.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog RUNIT(CODE)
    /// Value Char CODE
    /// Call ECR_TRACE("input", 0) From GESECRAN
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog RUNIT(CODE)
    /// Value Char CODE
    /// If TRACEON <> ""
    ///   Call ECR_TRACE("input", 0) From GESECRAN
    /// Endif
    /// End
    /// ```
    ///
    /// ## Options
    ///
    /// ### `traceCalls`
    ///
    /// The names of the subprograms that write a trace, compared without regard to case.
    /// Defaults to `["ECR_TRACE"]`.
    ///
    /// ```json,options
    /// {
    ///     "options": {
    ///         "traceCalls": ["WRITE_LOG"]
    ///     }
    /// }
    /// ```
    ///
    /// ```src,expect_diagnostic,use_options
    /// Subprog RUNIT(CODE)
    /// Value Char CODE
    /// Call WRITE_LOG("input") From LOGGER
    /// End
    /// ```
    ///
    pub NoUnguardedTrace {
        version: "next",
        name: "noUnguardedTrace",
        language: "l4g",
        recommended: false,
        severity: Severity::Warning,
    }
}

impl Rule for NoUnguardedTrace {
    type Query = Ast<L4gCallStatement>;
    type State = TextRange;
    type Signals = Option<Self::State>;
    type Options = NoUnguardedTraceOptions;

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let call = ctx.query();
        let name = call
            .name()
            .ok()?
            .as_l4g_name_reference()?
            .value_token()
            .ok()?;
        if !ctx.options().is_trace_call(name.text_trimmed()) {
            return None;
        }
        let guarded = call.syntax().ancestors().skip(1).any(|ancestor| {
            matches!(
                ancestor.kind(),
                L4gSyntaxKind::L4G_IF_STATEMENT
                    | L4gSyntaxKind::L4G_ELSIF_CLAUSE
                    | L4gSyntaxKind::L4G_ELSE_CLAUSE
            )
        });
        (!guarded).then(|| call.syntax().text_trimmed_range())
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This trace is written on every call."
                },
            )
            .note(markup! {
                "An unguarded trace fills the trace folder and prints the input values on every call."
            })
            .note(markup! {
                "Put the call under an "<Emphasis>"If"</Emphasis>" that tests the debug switch."
            }),
        )
    }
}
