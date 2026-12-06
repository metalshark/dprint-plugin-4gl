use biome_analyze::{Ast, Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::{AnyL4gClause, L4gClauseList, L4gFieldReference, L4gSyntaxKind};
use biome_rowan::{AstNode, AstNodeList, TextRange};

declare_lint_rule! {
    /// Disallow `Order By` on a read that has no key and no `Where`.
    ///
    /// Sorting a read that has no key and no condition sorts every row of the table. `Order By Key NAME` sorts on an index
    /// and is not reported. Add a `Where` on the key, or a key on the read, or drop the sort.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Local File TABLEA [AAA]
    /// Filter [AAA] Order By CODE
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Local File TABLEA [AAA]
    /// Filter [AAA] Where [AAA]CODE = 1 Order By CODE
    /// ```
    ///
    pub NoUnkeyedOrderBy {
        version: "next",
        name: "noUnkeyedOrderBy",
        language: "l4g",
        recommended: false,
        severity: Severity::Warning,
    }
}

impl Rule for NoUnkeyedOrderBy {
    type Query = Ast<L4gClauseList>;
    type State = TextRange;
    type Signals = Option<Self::State>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let clauses = ctx.query();
        // `Order By Key NAME` sorts on an index, so it is keyed.
        let order = clauses.iter().find_map(|c| match c {
            AnyL4gClause::L4gOrderByClause(c) => Some(c.syntax().text_trimmed_range()),
            AnyL4gClause::L4gOrderByPartsClause(c) => Some(c.syntax().text_trimmed_range()),
            _ => None,
        })?;
        if clauses.where_clause().is_some() {
            return None;
        }
        let parent = clauses.syntax().parent()?;
        let keyed = match parent.kind() {
            L4gSyntaxKind::L4G_DATABASE_STATEMENT | L4gSyntaxKind::L4G_FOR_KEY_HEADER => {
                // A key such as `[AAA]CODE = 1` names a field of the table.
                parent
                    .descendants()
                    .take_while(|n| n != clauses.syntax())
                    .any(|n| L4gFieldReference::can_cast(n.kind()))
            }
            _ => return None,
        };
        if keyed {
            return None;
        }
        Some(order)
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This "<Emphasis>"Order By"</Emphasis>" has no key and no "<Emphasis>"Where"</Emphasis>" to narrow the read."
                },
            )
            .note(markup! {
                "Sorting a read with no key or condition sorts every row of the table."
            })
            .note(markup! {
                "Add a "<Emphasis>"Where"</Emphasis>" on the key, sort on an indexed field, or drop the sort."
            }),
        )
    }
}
