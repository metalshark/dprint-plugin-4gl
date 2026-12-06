use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::{AnyL4gExpression, L4gBinaryExpression, L4gRoot, L4gSyntaxKind};
use biome_rowan::{AstNode, TextRange};
use std::collections::HashSet;

use crate::services::semantic::Semantic;

declare_lint_rule! {
    /// Disallow dividing by a variable that is never tested.
    ///
    /// A zero divisor stops the script with a run-time error. Test the divisor for zero before the division, and take a
    /// defined branch when it is zero.
    ///
    /// The rule reports the first division by a plain variable in a statement when no `If`, `Elsif`, `Case`, `When`,
    /// `While` or `Until` condition of the same subprogram names that variable. It does not check that the test comes
    /// before the division, or that it tests for zero.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE
    /// Local Integer TOTAL
    /// Local Integer COUNT
    /// COUNT = 10
    /// TOTAL = 100 / COUNT
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local Integer TOTAL
    /// Local Integer COUNT
    /// COUNT = 10
    /// If COUNT <> 0
    ///   TOTAL = 100 / COUNT
    /// Endif
    /// End
    /// ```
    ///
    pub NoUnguardedDivision {
        version: "next",
        name: "noUnguardedDivision",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

impl Rule for NoUnguardedDivision {
    type Query = Semantic<L4gRoot>;
    type State = (TextRange, String);
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let flow = ctx.flow();
        // The names each unit tests in a condition.
        let mut tested: HashSet<(usize, &str)> = HashSet::new();
        for entry in &flow.entries {
            if matches!(
                entry.kind,
                L4gSyntaxKind::L4G_IF_STATEMENT
                    | L4gSyntaxKind::L4G_ELSIF_CLAUSE
                    | L4gSyntaxKind::L4G_CASE_STATEMENT
                    | L4gSyntaxKind::L4G_WHEN_CLAUSE
                    | L4gSyntaxKind::L4G_WHILE_STATEMENT
                    | L4gSyntaxKind::L4G_REPEAT_STATEMENT
            ) {
                for name in &entry.names {
                    tested.insert((entry.unit, name.as_str()));
                }
            }
        }
        let mut seen_entries = HashSet::new();
        let mut found = Vec::new();
        for node in ctx.model().root().syntax().descendants() {
            let Some(division) = L4gBinaryExpression::cast_ref(&node) else {
                continue;
            };
            if !division
                .operator()
                .is_ok_and(|o| o.kind() == L4gSyntaxKind::SLASH)
            {
                continue;
            }
            let Ok(AnyL4gExpression::L4gNameReference(divisor)) = division.right() else {
                continue;
            };
            let Ok(token) = divisor.value_token() else {
                continue;
            };
            let name = token.text_trimmed().to_ascii_uppercase();
            let range = division.syntax().text_trimmed_range();
            let Some(index) = flow.entry_containing(range) else {
                continue;
            };
            // One finding per statement: the first division by a plain variable.
            if !seen_entries.insert(index) {
                continue;
            }
            if !tested.contains(&(flow.entries[index].unit, name.as_str())) {
                found.push((range, name));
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
                    "This divides by "<Emphasis>{name}</Emphasis>", which no condition tests."
                },
            )
            .note(markup! {
                "A zero divisor stops the script with a run-time error."
            })
            .note(markup! {
                "Test the divisor for zero before the division, and take a defined branch when it is zero."
            }),
        )
    }
}
