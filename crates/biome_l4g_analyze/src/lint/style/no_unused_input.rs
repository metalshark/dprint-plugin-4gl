use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_semantic::L4gDeclKind;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;

declare_lint_rule! {
    /// Disallow an input parameter that the script never reads.
    ///
    /// A parameter the script never reads is dead interface: the caller sends a value that does nothing. Remove the
    /// parameter from the `Subprog` header and from the publication, or use it.
    ///
    /// The rule reports a parameter declared with `Value` that no statement reads. Assigning to the parameter is not a
    /// read.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE(INPUT)
    /// Value Char INPUT
    /// Local Char RESULT(10)
    /// RESULT = "a"
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE(INPUT)
    /// Value Char INPUT
    /// Local Char RESULT(10)
    /// RESULT = INPUT
    /// End
    /// ```
    ///
    pub NoUnusedInput {
        version: "next",
        name: "noUnusedInput",
        language: "l4g",
        recommended: false,
        severity: Severity::Information,
    }
}

impl Rule for NoUnusedInput {
    type Query = Semantic<L4gRoot>;
    type State = (TextRange, String);
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let model = ctx.model();
        model
            .bindings()
            .iter()
            .filter(|b| {
                b.kind == L4gDeclKind::Parameter
                    && b.argument_mode == Some(L4gDeclKind::Value)
                    && model.is_unread(b)
            })
            .map(|b| (b.range, b.name.clone()))
            .collect()
    }

    fn diagnostic(_: &RuleContext<Self>, (range, name): &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "The input "<Emphasis>{name}</Emphasis>" is never read."
                },
            )
            .note(markup! {
                "A parameter the script never reads is dead interface: the caller sends a value that does nothing."
            })
            .note(markup! {
                "Remove the parameter from the header and from the publication, or use it."
            }),
        )
    }
}
