use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_semantic::SemanticModel;
use biome_l4g_semantic::{L4gCallScript, L4gCalleeKind, L4gDeclKind, UnitId};
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;
use std::collections::HashSet;

use crate::services::semantic::Semantic;

pub struct Unused {
    range: TextRange,
    name: String,
    /// `true` for a label, `false` for a variable.
    label: bool,
}

declare_lint_rule! {
    /// Disallow a local or a label that nothing uses.
    ///
    /// Unused names hide what the script really uses and mislead the next reader. Delete the declaration or the label,
    /// or use the name.
    ///
    /// The rule reports a variable declared with `Local`, `Const`, `Extern`, `Value` or `Variable` that no statement
    /// of the script names, and a `$LABEL` inside a program unit that no `Gosub`, `Goto`, `Onerrgo` or `Onintgo` of the
    /// script jumps to. Assigning to a name counts as using it. A name that a label reads counts as used by every
    /// program unit that jumps to the label, because the label runs in the scope of its caller.
    ///
    /// Code outside every program unit runs in the scope of whoever enters the script (a supervisor action such as
    /// `$OUVRE`), and a `Local` it declares lives on there for the next label entered. So a name declared outside every
    /// program unit counts as used when any code outside every program unit names it. A unit that runs `Gosub LABEL
    /// From SCRIPT` shares its locals with the other script, so none of them is reported. A name built at run time
    /// (`Assign "CRIT(1)" With ...`) is not seen.
    ///
    /// Parameters are left to `noUnusedInput`. A `Global` is not reported: other scripts may read it. A label outside
    /// every program unit is not reported either: another script (`Gosub LABEL From SCRIPT`) or the runtime may enter
    /// it.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE
    /// Local Char SPARE(10)
    /// Local Char USED(10)
    /// USED = "a"
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local Char USED(10)
    /// USED = "a"
    /// End
    /// ```
    ///
    pub NoUnusedLocals {
        version: "next",
        name: "noUnusedLocals",
        language: "l4g",
        recommended: true,
        severity: Severity::Information,
    }
}

/// The labels some jump of the script names.
fn jumped_labels(model: &SemanticModel) -> HashSet<&str> {
    model
        .calls()
        .iter()
        .filter(|call| call.callee.script == L4gCallScript::Local)
        .map(|call| call.callee.name.as_str())
        .collect()
}

impl Rule for NoUnusedLocals {
    type Query = Semantic<L4gRoot>;
    type State = Unused;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let model = ctx.model();
        let units = model.units();
        let top_level =
            |unit: UnitId| units[unit.0].parent.is_none() && !units[unit.0].kind.is_program();
        // The names that code outside every program unit uses: a `Local` of `$OUVRE` read by a later action label, or by
        // a helper label that a program unit also reaches.
        let top_level_names: HashSet<&str> = model
            .references()
            .iter()
            .filter(|reference| top_level(reference.unit))
            .map(|reference| reference.name.as_str())
            .collect();
        // `Gosub LABEL From SCRIPT` shares the caller's locals with the other script, which may read any of them: the
        // program units that make one, and whether code outside every program unit does.
        let mut hands_over: HashSet<usize> = HashSet::new();
        let mut top_level_hands_over = false;
        for call in model.calls() {
            if call.callee.kind == L4gCalleeKind::Gosub
                && call.callee.script != L4gCallScript::Local
            {
                if top_level(call.unit) {
                    top_level_hands_over = true;
                } else {
                    hands_over.insert(units[call.unit.0].owner(call.unit.0));
                }
            }
        }
        let mut found: Vec<Unused> = model
            .bindings()
            .iter()
            .filter(|binding| {
                matches!(
                    binding.kind,
                    L4gDeclKind::Local
                        | L4gDeclKind::Const
                        | L4gDeclKind::Variable
                        | L4gDeclKind::Value
                        | L4gDeclKind::Extern
                ) && model.references_of(binding).next().is_none()
                    && !if top_level(binding.unit) {
                        top_level_hands_over || top_level_names.contains(binding.name.as_str())
                    } else {
                        hands_over.contains(&units[binding.unit.0].owner(binding.unit.0))
                    }
            })
            .map(|binding| Unused {
                range: binding.range,
                name: binding.name.clone(),
                label: false,
            })
            .collect();
        let jumped = jumped_labels(model);
        found.extend(
            model
                .labels()
                .iter()
                .filter(|label| label.parent.is_some() && !jumped.contains(label.name.as_str()))
                .map(|label| Unused {
                    range: label.range,
                    name: label.name.clone(),
                    label: true,
                }),
        );
        found.sort_by_key(|u| u.range.start());
        found.into_boxed_slice()
    }

    fn diagnostic(_: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        let what = if state.label { "label" } else { "variable" };
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                state.range,
                markup! {
                    "The "{what}" "<Emphasis>{&state.name}</Emphasis>" is never used."
                },
            )
            .note(markup! {
                "Unused names hide what the script really uses and mislead the next reader."
            })
            .note(markup! {
                "Delete the declaration or the label, or use the name."
            }),
        )
    }
}
