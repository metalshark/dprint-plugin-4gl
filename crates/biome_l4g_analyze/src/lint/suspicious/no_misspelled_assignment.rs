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
use crate::utils::spelling_distance_or_prefix;

/// The order of the near-miss candidates: the first three letters, then the length.
fn near_key(name: &str) -> (&str, usize) {
    (name.get(..3).unwrap_or_default(), name.len())
}

fn bit(ch: char) -> u64 {
    1_u64.wrapping_shl(ch as u32)
}

fn suffix_mask(name: &str) -> u64 {
    name.chars()
        .rev()
        .take(6)
        .fold(0, |bits, ch| bits | bit(ch))
}

/// With at most two edits, two of the last four positions must survive
/// in the target's last six characters. Missing positions are wildcards.
/// Collisions and matches across names only add distance checks.
#[derive(Default)]
struct Endings([u64; 4]);

impl Endings {
    fn insert(&mut self, name: &str) {
        let mut chars = name.chars().rev();
        for mask in &mut self.0 {
            *mask |= chars.next().map_or(u64::MAX, bit);
        }
    }

    fn possible(&self, target: u64) -> bool {
        self.0.iter().filter(|&&m| m & target != 0).nth(1).is_some()
    }
}

/// Limit how many neighbors a single matching suffix can pull into a
/// distance search. Every block is eligible, including the final partial one.
const BLOCK_SIZE: usize = 32;

/// Names arrive in prefix, length and lexical order.
#[derive(Default)]
struct Candidates<'a> {
    names: Vec<&'a Binding>,
    groups: Vec<NameGroup<'a>>,
}

struct NameGroup<'a> {
    key: (&'a str, usize),
    range: std::ops::Range<usize>,
    endings: Endings,
}

impl<'a> Candidates<'a> {
    fn push(&mut self, binding: &'a Binding) {
        let key = near_key(&binding.name);
        let start = self.names.len();
        self.names.push(binding);
        if let Some(last) = self.groups.last_mut()
            && last.key == key
            && last.range.len() < BLOCK_SIZE
        {
            last.range.end += 1;
            last.endings.insert(&binding.name);
        } else {
            let mut endings = Endings::default();
            endings.insert(&binding.name);
            self.groups.push(NameGroup {
                key,
                range: start..start + 1,
                endings,
            });
        }
    }

    fn suggest(&self, name: &str) -> Option<&'a Binding> {
        let prefix = name.get(..3)?;
        let low = (prefix, name.len().saturating_sub(2));
        let high = (prefix, name.len() + 2);
        let start = self.groups.partition_point(|group| group.key < low);
        let ending = suffix_mask(name);
        let mut best: Option<&Binding> = None;
        let mut groups = &self.groups[start..];
        while let Some((group, rest)) = groups.split_first() {
            groups = rest;
            if group.key > high || best.is_some_and(|b| group.key.1 > b.name.len()) {
                break;
            }
            if group.endings.possible(ending)
                && let Some(prefix) = near_miss(&self.names[group.range.clone()], name, &mut best)
            {
                // Within a key, names sharing the rejected prefix are contiguous.
                // Keep the first mixed block so we still search its other names.
                let rejected = |next: &NameGroup| {
                    next.key == group.key && self.names[next.range.end - 1].name.starts_with(prefix)
                };
                if rest.first().is_some_and(rejected) {
                    groups = &rest[rest.partition_point(rejected)..];
                }
            }
        }
        best
    }
}

/// The first matching length wins. Within it, prefer the earliest declaration.
fn near_miss<'a>(
    mut candidates: &[&'a Binding],
    name: &str,
    best: &mut Option<&'a Binding>,
) -> Option<&'a str> {
    while let Some((&candidate, rest)) = candidates.split_first() {
        candidates = rest;
        if best.is_some_and(|b| b.id <= candidate.id) {
            continue;
        }
        match spelling_distance_or_prefix(&candidate.name, name, false) {
            Ok(1 | 2) => *best = Some(candidate),
            Ok(_) => {}
            Err(rejected) => {
                let same_prefix = |b: &&Binding| b.name.starts_with(rejected);
                if rest.last().is_none_or(same_prefix) {
                    return Some(rejected);
                }
                if rest.first().is_some_and(same_prefix) {
                    candidates = &rest[rest.partition_point(same_prefix)..];
                }
            }
        }
    }
    None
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
        near_candidates.sort_unstable_by_key(|b| (near_key(&b.name), &b.name, b.id));
        // Each list inherits the same ordering. Caller-scope labels can suggest
        // only their own declarations, even for script and file bindings.
        let mut shared = Candidates::default();
        let mut groups = FxHashMap::<usize, Candidates>::default();
        let mut callers = FxHashMap::<UnitId, Candidates>::default();
        for binding in near_candidates {
            if model.runs_in_caller_scope(binding.unit) {
                callers.entry(binding.unit).or_default().push(binding);
            }
            if matches!(binding.scope, BindingScope::Script | BindingScope::File) {
                shared.push(binding);
            } else {
                groups
                    .entry(model.scope_group(binding.unit))
                    .or_default()
                    .push(binding);
            }
        }
        let suggest = |name: &str, unit: UnitId| {
            if model.runs_in_caller_scope(unit) {
                return callers.get(&unit)?.suggest(name);
            }
            let local = groups
                .get(&model.scope_group(unit))
                .and_then(|group| group.suggest(name));
            local
                .into_iter()
                .chain(shared.suggest(name))
                .min_by_key(|b| (b.name.len(), b.id))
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
                .or_insert_with(|| suggest(key.1, key.0))
            {
                found.push(Misspelled {
                    range: reference.range,
                    name: reference.name.clone(),
                    near: near.name.clone(),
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

#[test]
fn prefix_pruning_agrees_with_a_full_search() {
    use std::fmt::Write;

    let mut source = String::from("Subprog SAMPLE\n");
    for i in (0..256).rev() {
        writeln!(
            source,
            "Local Integer ABC{i:02X}\nLocal Integer ABC000{i:02X}"
        )
        .unwrap();
    }
    source.push_str("Local Integer ABC00101\nLocal Integer ABCZZZ01\nLocal Integer ABCZZZ02\nLocal Integer EXTRAITEMZ\nEnd\n");
    let parse = biome_l4g_parser::parse_l4g(&source);
    assert!(parse.diagnostics().is_empty());
    let model = biome_l4g_semantic::semantic_model(&parse.tree());
    let mut bindings: Vec<_> = model.bindings().iter().collect();
    assert_eq!(bindings.len(), 516);
    bindings.sort_unstable_by_key(|b| (near_key(&b.name), &b.name, b.id));
    let mut index = Candidates::default();
    for binding in &bindings {
        index.push(binding);
    }
    assert!(index.groups.len() > 3);
    assert!(!index.groups[0].endings.possible(suffix_mask("Z")));
    for i in 0..32 {
        for name in [
            format!("ABC{i:02X}"),
            format!("ABC00Z{i:02X}"),
            format!("ABCZZZ{i:02X}"),
        ] {
            let expected = bindings
                .iter()
                .copied()
                .filter(|b| matches!(crate::spelling_distance(&b.name, &name, false), 1 | 2))
                .min_by_key(|b| (b.name.len(), b.id));
            assert_eq!(index.suggest(&name), expected, "{name}");
        }
    }
}

#[test]
fn suffix_filter_keeps_insertions_and_deletions_at_the_end() {
    for (source, target) in [
        ("ABCXYZ", "ABCX"),
        ("ABCÉÉÉÉ", "ABCÉÉ"),
        ("ABC", "ABCXY"),
        ("ABCXYZ", "ABCXYZ12"),
        ("ABCXYZ", "ABCXYA"),
        ("ABCXYZ", "ABCXAB"),
    ] {
        let mut endings = Endings::default();
        endings.insert(source);
        assert!(endings.possible(suffix_mask(target)));
    }
    let mut endings = Endings::default();
    endings.insert("COU0000AAAX");
    assert!(!endings.possible(suffix_mask("COU0000BBBX")));
}
