use crate::options::NoLongSubprogramOptions;
use biome_analyze::{Ast, Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::{AnyL4gStatement, L4gSubprogStatement, L4gSyntaxKind};
use biome_rowan::AstNode;
use biome_rowan::WalkEvent;

declare_lint_rule! {
    /// Disallow a subprogram that is too long or too deeply nested.
    ///
    /// A long or deeply nested subprogram is hard to review, and defects collect there. Split it into named
    /// subprograms, one per step.
    ///
    /// The rule counts every statement of the subprogram, the `Elsif`, `Else` and `When` branches included, and the
    /// deepest nesting of `If`, `Case`, `While`, `Repeat` and `For` blocks.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```json,options
    /// {
    ///     "options": {
    ///         "maxStatements": 3
    ///     }
    /// }
    /// ```
    ///
    /// ```src,expect_diagnostic,use_options
    /// Subprog STEPS
    /// Local Char TEXT(10)
    /// TEXT = "a"
    /// TEXT = "b"
    /// TEXT = "c"
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog STEPS
    /// Local Char TEXT(10)
    /// TEXT = "a"
    /// End
    /// ```
    ///
    /// ## Options
    ///
    /// ### `maxStatements`
    ///
    /// The most statements a subprogram may hold. Defaults to `150`.
    ///
    /// ### `maxDepth`
    ///
    /// The deepest nesting of blocks a subprogram may hold. Defaults to `5`.
    ///
    /// ```json,options
    /// {
    ///     "options": {
    ///         "maxDepth": 1
    ///     }
    /// }
    /// ```
    ///
    /// ```src,expect_diagnostic,use_options
    /// Subprog NESTED(FLAG)
    /// Value Integer FLAG
    /// If FLAG = 1
    ///   While FLAG < 3
    ///     FLAG = FLAG + 1
    ///   Wend
    /// Endif
    /// End
    /// ```
    ///
    pub NoLongSubprogram {
        version: "next",
        name: "noLongSubprogram",
        language: "l4g",
        recommended: false,
        severity: Severity::Information,
    }
}

/// Which limit the subprogram passes.
pub enum Excess {
    Statements {
        name: String,
        count: usize,
        limit: u16,
    },
    Depth {
        name: String,
        depth: usize,
        limit: u16,
    },
}

const BLOCKS: &[L4gSyntaxKind] = &[
    L4gSyntaxKind::L4G_IF_STATEMENT,
    L4gSyntaxKind::L4G_CASE_STATEMENT,
    L4gSyntaxKind::L4G_WHILE_STATEMENT,
    L4gSyntaxKind::L4G_REPEAT_STATEMENT,
    L4gSyntaxKind::L4G_FOR_STATEMENT,
];

const BRANCHES: &[L4gSyntaxKind] = &[
    L4gSyntaxKind::L4G_ELSIF_CLAUSE,
    L4gSyntaxKind::L4G_ELSE_CLAUSE,
    L4gSyntaxKind::L4G_WHEN_CLAUSE,
    L4gSyntaxKind::L4G_WHEN_DEFAULT_CLAUSE,
];

impl Rule for NoLongSubprogram {
    type Query = Ast<L4gSubprogStatement>;
    type State = Excess;
    type Signals = Vec<Self::State>;
    type Options = NoLongSubprogramOptions;

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let subprogram = ctx.query();
        let Ok(name) = subprogram.name().and_then(|n| n.value_token()) else {
            return Vec::new();
        };
        let name = name.text_trimmed().to_string();
        let options = ctx.options();
        // The subprogram itself counts as one statement.
        let mut count = 1;
        let mut depth = 0usize;
        let mut deepest = 0usize;
        for event in subprogram.syntax().preorder() {
            match event {
                WalkEvent::Enter(node) => {
                    if &node == subprogram.syntax() {
                        continue;
                    }
                    let kind = node.kind();
                    if BLOCKS.contains(&kind) {
                        depth += 1;
                        deepest = deepest.max(depth);
                    }
                    let is_statement = AnyL4gStatement::cast_ref(&node).is_some_and(|s| {
                        !matches!(
                            s,
                            AnyL4gStatement::L4gStatementSeparator(_)
                                | AnyL4gStatement::L4gBogusStatement(_)
                        )
                    });
                    // The `End` that closes the subprogram is part of its header, not a statement of the body.
                    let closes = kind == L4gSyntaxKind::L4G_END_STATEMENT
                        && node.parent().is_some_and(|p| &p == subprogram.syntax());
                    if (is_statement && !closes) || BRANCHES.contains(&kind) {
                        count += 1;
                    }
                }
                WalkEvent::Leave(node) => {
                    if BLOCKS.contains(&node.kind()) {
                        depth -= 1;
                    }
                }
            }
        }
        let mut found = Vec::new();
        if count > usize::from(options.max_statements) {
            found.push(Excess::Statements {
                name: name.clone(),
                count,
                limit: options.max_statements,
            });
        }
        if deepest > usize::from(options.max_depth) {
            found.push(Excess::Depth {
                name,
                depth: deepest,
                limit: options.max_depth,
            });
        }
        found
    }

    fn diagnostic(ctx: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        let range = ctx.query().syntax().text_trimmed_range();
        let range = ctx
            .query()
            .name()
            .ok()
            .map_or(range, |n| n.syntax().text_trimmed_range());
        Some(
            match state {
                Excess::Statements { name, count, limit } => RuleDiagnostic::new(
                    rule_category!(),
                    range,
                    markup! {
                        "The subprogram "<Emphasis>{name}</Emphasis>" has "{count}" statements. The limit is "{limit}"."
                    },
                ),
                Excess::Depth { name, depth, limit } => RuleDiagnostic::new(
                    rule_category!(),
                    range,
                    markup! {
                        "The subprogram "<Emphasis>{name}</Emphasis>" is nested "{depth}" levels deep. The limit is "{limit}"."
                    },
                ),
            }
            .note(markup! {
                "A long or deeply nested subprogram is hard to review, and defects collect there."
            })
            .note(markup! {
                "Split it into named subprograms, one per step."
            }),
        )
    }
}
