use biome_analyze::{Ast, Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::{AnyL4gStatement, L4gStatementList};
use biome_rowan::{AstNode, AstNodeList, TextRange};

declare_lint_rule! {
    /// Disallow statements after an unconditional `End` or `Return`.
    ///
    /// A statement after an `End` or a `Return` in the same block never runs and misleads the reader about what the
    /// script does. A label or the start of a subprogram ends the dead stretch. A label block or a transaction whose
    /// body ends with an `End` or a `Return` makes the statements after it dead, the closing `Commit` or `Rollback`
    /// included.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog RUNIT
    /// Local Char TEXT(10)
    /// Return
    /// TEXT = "a"
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog RUNIT
    /// Local Char TEXT(10)
    /// TEXT = "a"
    /// Return
    /// End
    /// ```
    ///
    pub NoDeadCode {
        version: "next",
        name: "noDeadCode",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

impl Rule for NoDeadCode {
    type Query = Ast<L4gStatementList>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let mut dead = false;
        let mut found = Vec::new();
        for statement in ctx.query().iter() {
            match &statement {
                AnyL4gStatement::L4gStatementSeparator(_)
                | AnyL4gStatement::L4gBogusStatement(_) => {
                    continue;
                }
                AnyL4gStatement::L4gLabelStatement(_)
                | AnyL4gStatement::L4gLabelBlock(_)
                | AnyL4gStatement::L4gSubprogStatement(_) => {
                    dead = false;
                }
                _ => {}
            }
            if dead {
                found.push(statement.syntax().text_trimmed_range());
                continue;
            }
            dead = match &statement {
                AnyL4gStatement::L4gReturnStatement(_) | AnyL4gStatement::L4gEndStatement(_) => {
                    true
                }
                AnyL4gStatement::L4gLabelBlock(block) => ends_with_exit(&block.body()),
                // The statement that closes the transaction comes after the body, so it is dead too.
                AnyL4gStatement::L4gTransactionBlock(block) => {
                    let exits = ends_with_exit(&block.body());
                    if let Some(end) = block.end().filter(|_| exits) {
                        found.push(end.syntax().text_trimmed_range());
                    }
                    exits
                }
                _ => false,
            };
        }
        found.into_boxed_slice()
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This statement can never run."
                },
            )
            .note(markup! {
                "It follows an "<Emphasis>"End"</Emphasis>" or a "<Emphasis>"Return"</Emphasis>" in the same block."
            })
            .note(markup! {
                "Delete the unreachable statements, or move them before the exit."
            }),
        )
    }
}

/// `true` when the last statement of `body` is an `End` or a `Return`.
fn ends_with_exit(body: &L4gStatementList) -> bool {
    body.iter()
        .rev()
        .find(|s| !matches!(s, AnyL4gStatement::L4gStatementSeparator(_)))
        .is_some_and(|s| {
            matches!(
                s,
                AnyL4gStatement::L4gReturnStatement(_) | AnyL4gStatement::L4gEndStatement(_)
            )
        })
}
