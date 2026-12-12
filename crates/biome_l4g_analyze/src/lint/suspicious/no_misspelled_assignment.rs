use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_semantic::events::RefContext;
use biome_l4g_semantic::events::{AssignTarget, SemanticEvent};
use biome_l4g_semantic::{Binding, BindingScope, L4gDeclKind, UnitId};
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;
use rustc_hash::FxHashMap;
use std::collections::HashSet;

use crate::services::semantic::Semantic;
use crate::utils::spelling_distance;

/// The most declared names a finding is compared with for a near miss, so that the cost per finding is bounded.
const MAX_NEAR_CANDIDATES: usize = 64;

/// The order of the near-miss candidates: the first three letters, then the length.
fn near_key(name: &str) -> (&str, usize) {
    (name.get(..3).unwrap_or_default(), name.len())
}

/// An assignment to an undeclared name next to a declared one.
pub struct Misspelled {
    range: TextRange,
    name: String,
    /// The declared name that differs by one or two letters: probably what was meant.
    near: String,
}

declare_lint_rule! {
    /// Disallow an assignment to an undeclared variable whose name is one or two letters off a declared one.
    ///
    /// Assigning a name that is not declared creates a new local variable, so a misspelt target (`NOTICES` written
    /// where `NOTICE` was declared) leaves the declared variable unchanged, and the message is never shown. Correct the
    /// name to the declared one, or declare the new variable.
    ///
    /// The rule reports a plain assignment (`NAME = value`, `NAME(2) = value`) whose target does not resolve to a
    /// declaration in the subprogram or the script, when a declared variable that it sees and that nothing fills (no
    /// assignment, no call or command argument; a value parameter is filled by its caller) has a name of at least five
    /// letters with the same first three letters, and differs by one or two letters. An undeclared name with no
    /// such neighbour is an implicit local, as Sage's own examples write (`I=316` in a `Subprog`), and is not reported. Names that start with `G` are skipped,
    /// because a global of the platform dictionary may be declared in another script, and so are the platform's system
    /// variables (`mkstat`).
    ///
    /// The main body and a label that no program unit reaches (a supervisor action such as `$OUVRE`, or a label another
    /// script enters with `Gosub LABEL From SCRIPT`) run in the scope of whoever enters the script, so their target may
    /// be one of the caller's locals: there the neighbour must be declared in the same label.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE
    /// Local Char NOTICE(100)
    /// NOTICES = "ready"
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local Char NOTICE(100)
    /// NOTICE = "ready"
    /// TOTAL = 2
    /// End
    /// ```
    ///
    pub NoMisspelledAssignment {
        version: "next",
        name: "noMisspelledAssignment",
        language: "l4g",
        recommended: true,
        severity: Severity::Warning,
    }
}

impl Rule for NoMisspelledAssignment {
    type Query = Semantic<L4gRoot>;
    type State = Misspelled;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let model = ctx.model();
        // The statements that assign a plain variable, by the offset their target starts at.
        let assigned: HashSet<_> = model
            .events()
            .iter()
            .filter_map(|event| match event {
                SemanticEvent::Assignment(a) if matches!(a.target, AssignTarget::Variable(_)) => {
                    Some(a.range.start())
                }
                _ => None,
            })
            .collect();
        if assigned.is_empty() {
            return Box::default();
        }
        // Names that are declared but are not variables: labels, aliases and program units.
        let mut declared: HashSet<&str> = HashSet::new();
        declared.extend(model.labels().iter().map(|l| l.name.as_str()));
        declared.extend(model.aliases().iter().map(|a| a.name.as_str()));
        declared.extend(model.units().iter().filter_map(|u| u.name.as_deref()));
        // The declared variables that nothing fills, for the near miss: a misspelt assignment leaves its variable
        // unset. A value parameter is filled by its caller, and a name passed to a call or a command (`Rdseq`) may be
        // filled there.
        let mut filled: HashSet<&str> = model
            .references()
            .iter()
            .filter(|r| r.access.writes() || r.context == RefContext::Command)
            .map(|r| r.name.as_str())
            .collect();
        filled.extend(
            model
                .calls()
                .iter()
                .flat_map(|c| c.names.iter().map(String::as_str)),
        );
        let fillable = |b: &Binding| match b.kind {
            L4gDeclKind::Local | L4gDeclKind::Global | L4gDeclKind::Variable => true,
            L4gDeclKind::Parameter => b.argument_mode == Some(L4gDeclKind::Variable),
            _ => false,
        };
        // Sorted by the first three letters and the length, so that the names a finding can be near to are one slice.
        let mut near_candidates: Vec<&Binding> = model
            .bindings()
            .iter()
            .filter(|b| {
                b.name.len() >= 5
                    && !b.name.starts_with('G')
                    && fillable(b)
                    && !filled.contains(b.name.as_str())
            })
            .collect();
        if near_candidates.is_empty() {
            return Box::default();
        }
        near_candidates.sort_unstable_by_key(|b| (near_key(&b.name), b.id));
        // Index the sorted positions so a lookup skips unrelated units. A caller-scope
        // label sees only its own declarations, even for script and file bindings.
        let mut shared = Vec::new();
        let mut groups = FxHashMap::<usize, Vec<usize>>::default();
        let mut callers = FxHashMap::<UnitId, Vec<usize>>::default();
        for (index, binding) in near_candidates.iter().enumerate() {
            if model.runs_in_caller_scope(binding.unit) {
                callers.entry(binding.unit).or_default().push(index);
            }
            if matches!(binding.scope, BindingScope::Script | BindingScope::File) {
                shared.push(index);
            } else {
                groups
                    .entry(model.scope_group(binding.unit))
                    .or_default()
                    .push(index);
            }
        }
        let near_miss = |name: &str, unit: UnitId| {
            let prefix = name.get(..3)?;
            let (local, common) = if model.runs_in_caller_scope(unit) {
                (callers.get(&unit), &[][..])
            } else {
                (groups.get(&model.scope_group(unit)), shared.as_slice())
            };
            let low = (prefix, name.len().saturating_sub(2));
            let high = (prefix, name.len() + 2);
            let start = |indices: &[usize]| {
                indices.partition_point(|&i| near_key(&near_candidates[i].name) < low)
            };
            let local = local.map_or(&[][..], Vec::as_slice);
            let mut local = local[start(local)..].iter().peekable();
            let mut common = common[start(common)..].iter().peekable();
            // Merge by original rank before applying the cap or choosing a suggestion.
            std::iter::from_fn(|| match (local.peek(), common.peek()) {
                (Some(a), Some(b)) if a < b => local.next(),
                (_, Some(_)) => common.next(),
                _ => local.next(),
            })
            .map(|&i| near_candidates[i].name.as_str())
            .take_while(|candidate| near_key(candidate) <= high)
            .take(MAX_NEAR_CANDIDATES)
            .find(|candidate| (1..=2).contains(&spelling_distance(candidate, name, false)))
        };
        let mut suggestions = FxHashMap::default();
        let mut found = Vec::new();
        for reference in model.references() {
            if !(reference.access.writes()
                && reference.is_unresolved()
                && reference.scope_code.is_none()
                && !reference.name.starts_with('G')
                && assigned.contains(&reference.range.start())
                && !declared.contains(reference.name.as_str()))
            {
                continue;
            }
            // Bound the cache even when every assignment introduces a new name.
            if suggestions.len() == 256 {
                suggestions.clear();
            }
            let key = (reference.unit, reference.name.as_str());
            if let Some(near) = *suggestions
                .entry(key)
                .or_insert_with(|| near_miss(key.1, key.0))
            {
                found.push(Misspelled {
                    range: reference.range,
                    name: reference.name.clone(),
                    near: near.to_owned(),
                });
            }
        }
        found.into_boxed_slice()
    }

    fn diagnostic(_: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                state.range,
                markup! {
                    "This assigns to "<Emphasis>{&state.name}</Emphasis>", which the script does not declare: did you mean "<Emphasis>{&state.near}</Emphasis>"?"
                },
            )
            .note(markup! {
                "Assigning an undeclared name creates a new local variable, so "<Emphasis>{&state.near}</Emphasis>" is left unchanged."
            })
            .note(markup! {
                "Correct the name to the declared one, or declare the new variable."
            }),
        )
    }
}
