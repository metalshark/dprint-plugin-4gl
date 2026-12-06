use crate::options::NoSecretInOutputOptions;
use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_semantic::SemanticModel;
use biome_l4g_semantic::events::{AssignTarget, SemanticEvent};
use biome_l4g_semantic::known::is_secret_name;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::{AstNode, TextRange};
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::LazyLock;

use crate::services::semantic::Semantic;
use crate::utils::string_literals;

/// A query-string parameter with a credential-like name: `&Pass=`, `?token=`.
static SECRET_PARAMETER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)[?&;]\s*\w*(pas|pwd|token|secret)\w*\s*=").unwrap());

declare_lint_rule! {
    /// Disallow a credential that reaches a trace, a file, a URL, a table or a caller.
    ///
    /// A password or a token must not reach a trace, a file, a URL or the caller of a subprogram. A name is read as a
    /// credential when a run of its letters ends with `PASS`, `PASSWORD`, `PASSWD` or `PWD` (not `COMPASS` or `BYPASS`)
    /// or holds `TOKEN` or `SECRET`, and so is every variable assigned a value that reads a
    /// credential, to a fixed point.
    ///
    /// The sinks are:
    ///
    /// - a call to a trace subprogram (the `traceCalls` option, `ECR_TRACE` by default);
    /// - a `Return`;
    /// - `Wrseq`, `Putseq`, `Writeb`, `Openo` and `Openio`;
    /// - a value written to a table field;
    /// - an assignment whose string literal is part of a URL (`http://` and `https://`, or the `urlMarkers` option, or a
    ///   query-string parameter with a credential-like name such as `&Pass=`).
    ///
    /// There is no fix.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE(CODE)
    /// Value Char CODE
    /// Local Char UPASS(50)
    /// UPASS = CODE
    /// Call ECR_TRACE("pass " + UPASS, 0) From GESECRAN
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE(CODE)
    /// Value Char CODE
    /// Call ECR_TRACE("code " + CODE, 0) From GESECRAN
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
    /// ### `urlMarkers`
    ///
    /// Text that marks a string literal as part of a URL, compared without regard to case.
    /// Defaults to `["http://", "https://"]`.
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
    /// Subprog SAMPLE(CODE)
    /// Value Char CODE
    /// Local Char UPASS(50)
    /// UPASS = CODE
    /// Call WRITE_LOG("pass " + UPASS) From LOGGER
    /// End
    /// ```
    ///
    pub NoSecretInOutput {
        version: "next",
        name: "noSecretInOutput",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

impl Rule for NoSecretInOutput {
    type Query = Semantic<L4gRoot>;
    type State = (TextRange, String, &'static str);
    type Signals = Box<[Self::State]>;
    type Options = NoSecretInOutputOptions;

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let model = ctx.model();
        let options = ctx.options();
        // One finding per statement, the first sink in source order.
        let mut found: BTreeMap<(u32, u32), (TextRange, String, &'static str)> = BTreeMap::new();
        let mut add = |range: TextRange, name: String, sink: &'static str| {
            found
                .entry((range.start().into(), range.end().into()))
                .or_insert((range, name, sink));
        };
        for event in model.events() {
            match event {
                SemanticEvent::Assignment(a) => {
                    let mut names = a.names.clone();
                    match &a.target {
                        AssignTarget::Variable(name) => names.push(name.clone()),
                        AssignTarget::Field { field, .. }
                        | AssignTarget::MaskField { field, .. } => {
                            names.push(field.clone());
                        }
                        _ => {}
                    }
                    let Some(secret) = secret_in(model, &names) else {
                        continue;
                    };
                    let literals = string_literals(a.value.syntax());
                    if literals
                        .iter()
                        .any(|l| options.has_url_marker(l) || SECRET_PARAMETER.is_match(l))
                    {
                        add(a.range, secret, "a URL");
                    }
                }
                SemanticEvent::Return { range, names } => {
                    if let Some(secret) = secret_in(model, names) {
                        add(*range, secret, "a returned value");
                    }
                }
                SemanticEvent::Command(c)
                    if ["wrseq", "putseq", "writeb", "openo", "openio"]
                        .contains(&c.verb.as_str()) =>
                {
                    if let Some(secret) = secret_in(model, &c.names) {
                        add(c.range, secret, "a file write");
                    }
                }
                SemanticEvent::Call(c) if options.is_trace_call(&c.callee.name) => {
                    if let Some(secret) = secret_in(model, &c.names) {
                        add(c.callee.range, secret, "a trace");
                    }
                }
                SemanticEvent::TableWrite(w) => {
                    if let Some(secret) = secret_in(model, &w.names) {
                        add(w.range, secret, "a table write");
                    }
                }
                _ => {}
            }
        }
        found.into_values().collect()
    }

    fn diagnostic(_: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        let (range, name, sink) = state;
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "The credential "<Emphasis>{name}</Emphasis>" reaches "{*sink}"."
                },
            )
            .note(markup! {
                "A password or a token must not reach a trace, a file, a URL, a table or a caller."
            })
            .note(markup! {
                "Remove the credential from the output. Pass it to the one call that needs it, and keep it out of URLs and globals."
            }),
        )
    }
}

/// The first of `names` that holds a credential.
fn secret_in(model: &SemanticModel, names: &[String]) -> Option<String> {
    names
        .iter()
        .find(|n| model.taint().is_secret(n) || is_secret_name(n))
        .cloned()
}
