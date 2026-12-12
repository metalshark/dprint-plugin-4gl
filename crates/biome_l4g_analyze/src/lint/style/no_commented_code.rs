use biome_analyze::{Ast, Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;
use regex::Regex;
use std::sync::LazyLock;

use crate::utils::comments;

/// A comment that opens with a statement verb or an assignment to a working variable, and holds a bracket, an equals sign
/// or a semicolon.
static CODE_COMMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:W[A-Z]+\s*=|(?:Call|Write|Rewrite|Delete|Read|If|Endif|Local|Value|Return|Execsql|WX|Trbegin|Commit)\b.*[=(;])",
    )
    .unwrap()
});

declare_lint_rule! {
    /// Disallow commented-out code.
    ///
    /// Code kept in a comment is read as live logic and goes stale. The version history keeps the old text.
    ///
    /// A comment is reported when it opens with a statement verb (`Call`, `Write`, `Read`, `If`, `Local`, `Return` and
    /// the like) or an assignment, and holds a parenthesis, an equals sign or a semicolon.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Local Char TEXT(10)
    /// # Call LOGGER("old", 0) From TRACER
    /// TEXT = "a"
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Local Char TEXT(10)
    /// # checked by the caller before this point
    /// TEXT = "a"
    /// ```
    ///
    pub NoCommentedCode {
        version: "next",
        name: "noCommentedCode",
        language: "l4g",
        recommended: true,
        severity: Severity::Information,
    }
}

impl Rule for NoCommentedCode {
    type Query = Ast<L4gRoot>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        comments(ctx.query())
            .filter(|comment| CODE_COMMENT.is_match(&comment.text))
            .map(|comment| comment.range)
            .collect()
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This comment holds commented-out code."
                },
            )
            .note(markup! {
                "Code kept in a comment is read as live logic and goes stale."
            })
            .note(markup! {
                "Delete the commented code. The version history keeps the old text."
            }),
        )
    }
}
