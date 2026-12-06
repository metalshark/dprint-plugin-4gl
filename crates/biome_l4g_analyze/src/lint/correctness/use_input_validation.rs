use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_semantic::{L4gDeclKind, Reference, ReferenceId};
use biome_l4g_syntax::{L4gRoot, L4gSyntaxKind};
use biome_rowan::TextRange;
use rustc_hash::FxHashMap;

use crate::services::semantic::Semantic;

declare_lint_rule! {
    /// Require a test of each input before the script uses it.
    ///
    /// A blank or wrong input reaches a read, a write or a key and gives an empty or wrong result. Test each input for
    /// blank and range at the top of the subprogram, and return a status when it fails.
    ///
    /// The rule reports a parameter that the subprogram (and its labels) uses, when no `If`, `Elsif`, `Case`, `When`,
    /// `While` or `Repeat` condition of the same subprogram names it. It does not check that the test comes first, or
    /// that it tests for a blank. A `Variable` parameter (an output) and a parameter used as the key of a `Read`,
    /// `Readlock` or `Look` are not reported.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE(INPUT)
    /// Value Char INPUT
    /// Local Char COPY(10)
    /// COPY = INPUT
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE(INPUT)
    /// Value Char INPUT
    /// Local Char COPY(10)
    /// If INPUT = ""
    ///   Return
    /// Endif
    /// COPY = INPUT
    /// End
    /// ```
    ///
    pub UseInputValidation {
        version: "next",
        name: "useInputValidation",
        language: "l4g",
        recommended: false,
        severity: Severity::Error,
    }
}

impl Rule for UseInputValidation {
    type Query = Semantic<L4gRoot>;
    type State = (TextRange, String);
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let model = ctx.model();
        let flow = ctx.flow();
        let uses_of = |references: &mut dyn Iterator<Item = &Reference>| {
            let mut uses = Uses::default();
            for entry in references.filter_map(|r| flow.entry_containing(r.range)) {
                uses.used = true;
                // A keyed read with a wrong key finds no record, which the script sees in `fstat`.
                uses.keyed |= flow.read_alias(entry).is_some();
                // A condition tests the input when a reference sits in the header of a condition statement.
                uses.checked |= matches!(
                    flow.entries[entry].kind,
                    L4gSyntaxKind::L4G_IF_STATEMENT
                        | L4gSyntaxKind::L4G_ELSIF_CLAUSE
                        | L4gSyntaxKind::L4G_CASE_STATEMENT
                        | L4gSyntaxKind::L4G_WHEN_CLAUSE
                        | L4gSyntaxKind::L4G_WHILE_STATEMENT
                        | L4gSyntaxKind::L4G_REPEAT_STATEMENT
                );
            }
            uses
        };
        // The uses in labels that several program units share, read once per shared slice.
        let mut shared: FxHashMap<*const ReferenceId, Uses> = FxHashMap::default();
        let mut found = Vec::new();
        for binding in model.bindings() {
            // A `Variable` parameter returns a value to the caller rather than taking one.
            if binding.kind != L4gDeclKind::Parameter
                || binding.argument_mode == Some(L4gDeclKind::Variable)
            {
                continue;
            }
            let own = uses_of(&mut binding.references.iter().map(|id| model.reference(*id)));
            let slice = model.shared_references_of(binding);
            let more = *shared
                .entry(slice.as_ptr())
                .or_insert_with(|| uses_of(&mut slice.iter().map(|id| model.reference(*id))));
            let used = own.used || more.used;
            if used && !(own.keyed || more.keyed) && !(own.checked || more.checked) {
                found.push((binding.range, binding.name.clone()));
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
                    "The input "<Emphasis>{name}</Emphasis>" is used without a blank or validity check."
                },
            )
            .note(markup! {
                "A blank or wrong input reaches a read, a write or a key and gives an empty or wrong result."
            })
            .note(markup! {
                "Test each input for blank and range at the top of the subprogram and return a status when it fails."
            }),
        )
    }
}

/// How a parameter's references use it.
#[derive(Clone, Copy, Default)]
struct Uses {
    used: bool,
    keyed: bool,
    checked: bool,
}
