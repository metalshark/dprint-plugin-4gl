use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_semantic::L4gDeclKind;
use biome_l4g_semantic::events::SemanticEvent;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;
use std::collections::BTreeSet;

use crate::services::semantic::Semantic;
use crate::utils::followed_by_paren;

declare_lint_rule! {
    /// Disallow indexing a parameter that is declared without a dimension.
    ///
    /// Indexing a parameter declared as a single value reads or writes past that value. Declare the parameter with a
    /// dimension, or remove the index.
    ///
    /// The rule looks at the parameters declared with `Value` or `Variable` and no parenthesis at all after the name,
    /// and reports the first statement of the script that follows the name with a parenthesis. A parameter that any
    /// declaration of the same name gives a parenthesis is not reported, and nor is a statement that holds a `Call`,
    /// `Func` or `Evalue`. The rule reads one script: a caller that passes a dimensioned variable into the parameter is
    /// not known to it.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE(INPUT)
    /// Value Integer INPUT
    /// INPUT(1) = 5
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE(INPUT)
    /// Value Integer INPUT(10)
    /// INPUT(1) = 5
    /// End
    /// ```
    ///
    pub NoScalarIndexing {
        version: "next",
        name: "noScalarIndexing",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

impl Rule for NoScalarIndexing {
    type Query = Semantic<L4gRoot>;
    type State = (TextRange, String);
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let model = ctx.model();
        let root = model.root();
        let mut scalars: BTreeSet<&str> = BTreeSet::new();
        let mut dimmed: BTreeSet<&str> = BTreeSet::new();
        for event in model.events() {
            let SemanticEvent::Declaration(declared) = event else {
                continue;
            };
            if followed_by_paren(root, declared.range) {
                dimmed.insert(declared.name.as_str());
            } else if matches!(declared.kind, L4gDeclKind::Value | L4gDeclKind::Variable) {
                scalars.insert(declared.name.as_str());
            }
        }
        if scalars.is_empty() {
            return Box::default();
        }
        let flow = ctx.flow();
        let mut found = Vec::new();
        for name in scalars.difference(&dimmed) {
            let first = model
                .references()
                .iter()
                .filter(|r| r.name == *name && followed_by_paren(root, r.range))
                .filter(|r| {
                    !flow.entry_containing(r.range).is_some_and(|e| {
                        flow.entries[e].tokens.iter().any(|t| {
                            ["FUNC", "CALL", "EVALUE"]
                                .iter()
                                .any(|w| t.text_trimmed().eq_ignore_ascii_case(w))
                        })
                    })
                })
                .map(|r| r.range)
                .min_by_key(|r| r.start());
            if let Some(range) = first {
                found.push((range, (*name).to_string()));
            }
        }
        found.into_boxed_slice()
    }

    fn diagnostic(_: &RuleContext<Self>, (range, name): &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "The parameter "<Emphasis>{name}</Emphasis>" is indexed as an array, but it is declared without a dimension."
                },
            )
            .note(markup! {
                "Indexing a single value reads or writes past it."
            })
            .note(markup! {
                "Declare the parameter with a dimension, or remove the index."
            }),
        )
    }
}
