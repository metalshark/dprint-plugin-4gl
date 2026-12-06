use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::{L4gCommandStatement, L4gFieldReference, L4gNameReference};
use biome_rowan::{AstNode, TextRange};
use biome_string_case::StrLikeExtension;

use crate::services::semantic::Semantic;

declare_lint_rule! {
    /// Disallow operating-system commands, and file opens on a path chosen by input.
    ///
    /// `System` and `Run` start an operating-system command. `Openo`, `Openi` and `Openio` open a file: when the file
    /// name or path is built from an input of the subprogram, the caller picks the file.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog COPYIT(NAME)
    /// Value Char NAME
    /// System "copy " + NAME
    /// End
    /// ```
    ///
    /// ```src,expect_diagnostic
    /// Subprog OPENIT(NAME)
    /// Value Char NAME
    /// Openo NAME, 0 Using [CHAN]
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog OPENIT(NAME)
    /// Value Char NAME
    /// Local Char FOLDER(100)
    /// FOLDER = "REPORTS"
    /// Openo FOLDER, 0 Using [CHAN]
    /// End
    /// ```
    ///
    pub NoSystemCommand {
        version: "next",
        name: "noSystemCommand",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

/// What the rule found in a statement.
pub enum SystemCommand {
    /// `System` or `Run`.
    Command { range: TextRange, verb: String },
    /// A file open on a path built from input.
    OpenFromInput { range: TextRange, verb: String },
}

impl Rule for NoSystemCommand {
    type Query = Semantic<L4gCommandStatement>;
    type State = SystemCommand;
    type Signals = Option<Self::State>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let statement = ctx.query();
        let verb = statement.verb().ok()?;
        let verb = verb.text_trimmed().to_ascii_lowercase_cow();
        let range = statement.syntax().text_trimmed_range();
        match verb.as_ref() {
            "system" | "run" => Some(SystemCommand::Command {
                range,
                verb: verb.into_owned(),
            }),
            "openo" | "openi" | "openio" => {
                let taint = ctx.model().taint();
                let from_input = statement.syntax().descendants().any(|node| {
                    L4gNameReference::cast_ref(&node)
                        .and_then(|n| n.value_token().ok())
                        .is_some_and(|t| taint.is_marked(t.text_trimmed()))
                        || L4gFieldReference::cast_ref(&node)
                            .and_then(|f| f.field_name())
                            .is_some_and(|name| taint.is_marked(&name))
                });
                from_input.then(|| SystemCommand::OpenFromInput {
                    range,
                    verb: verb.into_owned(),
                })
            }
            _ => None,
        }
    }

    fn diagnostic(_: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        Some(match state {
            SystemCommand::Command { range, verb } => RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "The "<Emphasis>{verb}</Emphasis>" command runs an operating-system command."
                },
            )
            .note(markup! {
                "A command line that includes input lets the caller run what they choose."
            })
            .note(markup! {
                "Remove the command, or run only a fixed command and pass no input to it."
            }),
            SystemCommand::OpenFromInput { range, verb } => RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "The "<Emphasis>{verb}</Emphasis>" command opens a file on a path built from input."
                },
            )
            .note(markup! {
                "The caller picks which file is opened."
            })
            .note(markup! {
                "Build the path from a fixed folder and a validated name only."
            }),
        })
    }
}
