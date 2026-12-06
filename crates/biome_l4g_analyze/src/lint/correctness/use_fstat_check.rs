use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::syntax_ext::L4gTableAccess;
use biome_l4g_syntax::{L4gRoot, L4gSyntaxKind};
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;

/// How many statements after a read the rule looks at for a field of the record.
const WINDOW: usize = 8;

pub struct FieldBeforeCheck {
    alias: String,
    read: TextRange,
    field: TextRange,
}

declare_lint_rule! {
    /// Require `fstat` to be tested before the fields of a record that was just read are used.
    ///
    /// After a `Read`, `Readlock` or `Look` the record may not exist, and the fields of its alias then hold the values
    /// of the previous record. Test `fstat` right after the read and use the fields only in the branch where it
    /// succeeded.
    ///
    /// The rule looks at the next 8 statements of the same subprogram. It stops at the first statement that names
    /// `fstat`, at another read of the same alias, and at the end of the subprogram. The fields inside a
    /// `For [ALIAS]` loop over the same alias are not reported, because the loop only runs for rows that exist.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE(KEY)
    /// Value Char KEY
    /// Local File ORDER [ORD]
    /// Local Char TEXT(20)
    /// Read [ORD]CODE = KEY
    /// TEXT = [F:ORD]NAME
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE(KEY)
    /// Value Char KEY
    /// Local File ORDER [ORD]
    /// Local Char TEXT(20)
    /// Read [ORD]CODE = KEY
    /// If fstat
    ///   TEXT = [F:ORD]NAME
    /// Endif
    /// End
    /// ```
    ///
    pub UseFstatCheck {
        version: "next",
        name: "useFstatCheck",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

impl Rule for UseFstatCheck {
    type Query = Semantic<L4gRoot>;
    type State = FieldBeforeCheck;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let flow = ctx.flow();
        let mut found = Vec::new();
        for (index, entry) in flow.entries.iter().enumerate() {
            let Some(alias) = flow.read_alias(index) else {
                continue;
            };
            for next in index + 1..(index + 1 + WINDOW).min(flow.entries.len()) {
                let other = &flow.entries[next];
                if other.unit != entry.unit || other.kind == L4gSyntaxKind::L4G_SUBPROG_STATEMENT {
                    break;
                }
                if other.mentions_fstat {
                    break;
                }
                let reads_same = flow.table_accesses(next, L4gTableAccess::Read).any(|t| {
                    t.verb != "for"
                        && t.alias
                            .as_deref()
                            .is_some_and(|a| a.eq_ignore_ascii_case(alias))
                });
                if reads_same {
                    break;
                }
                if flow.is_for_over(next, alias) || flow.in_for_over(next, alias) {
                    continue;
                }
                if let Some(field) = flow.field_reads(next, alias).first() {
                    found.push(FieldBeforeCheck {
                        alias: alias.to_string(),
                        read: entry.range,
                        field: *field,
                    });
                    break;
                }
            }
        }
        found.into_boxed_slice()
    }

    fn diagnostic(_: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                state.field,
                markup! {
                    "A field of "<Emphasis>{&state.alias}</Emphasis>" is used before "<Emphasis>"fstat"</Emphasis>" is tested."
                },
            )
            .detail(
                state.read,
                markup! {
                    "This read is not checked."
                },
            )
            .note(markup! {
                "If the record does not exist, the fields still hold the values of the previous record."
            })
            .note(markup! {
                "Test "<Emphasis>"fstat"</Emphasis>" right after the read, and use the fields only in the branch where it succeeded."
            }),
        )
    }
}
