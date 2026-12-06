use biome_analyze::{Ast, Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::utils::{comments, file_start_range};

declare_lint_rule! {
    /// Require a custom script name and a header comment.
    ///
    /// Custom scripts are named with the reserved prefix `X`, `Y` or `Z`, so that they are told apart from standard
    /// scripts. (Generated scripts, named `W...`, are not analysed.) A comment in the first three lines says
    /// what the script is for.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic,file=REPORT.src
    /// # Prints the report.
    /// Local Integer COUNT
    /// ```
    ///
    /// ```src,expect_diagnostic,file=zreport.src
    /// Local Integer COUNT
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src,file=zreport.src
    /// # Prints the report.
    /// Local Integer COUNT
    /// ```
    ///
    pub UseScriptNaming {
        version: "next",
        name: "useScriptNaming",
        language: "l4g",
        recommended: false,
        severity: Severity::Information,
    }
}

/// What is missing.
pub enum Naming {
    /// The name has no `X`, `Y` or `Z` prefix.
    Prefix(String),
    /// No comment sits in the first three lines.
    Header,
}

/// `true` when the script name (without extension) starts with `X`, `Y` or `Z`.
fn has_custom_prefix(name: &str) -> bool {
    name.starts_with(['X', 'Y', 'Z', 'x', 'y', 'z'])
}

impl Rule for UseScriptNaming {
    type Query = Ast<L4gRoot>;
    type State = (Naming, TextRange);
    type Signals = Vec<Self::State>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let range = file_start_range(ctx.query());
        let mut found = Vec::new();
        if let Some(stem) = ctx.file_path().file_stem()
            && !has_custom_prefix(stem)
        {
            found.push((Naming::Prefix(stem.to_string()), range));
        }
        // Comments come in line order: the first one decides.
        if !comments(ctx.query()).next().is_some_and(|c| c.line <= 3) {
            found.push((Naming::Header, range));
        }
        found
    }

    fn diagnostic(_: &RuleContext<Self>, (naming, range): &Self::State) -> Option<RuleDiagnostic> {
        Some(match naming {
            Naming::Prefix(name) => RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "The script name "<Emphasis>{name}</Emphasis>" has no X, Y or Z prefix."
                },
            )
            .note(markup! {
                "Custom scripts carry a reserved prefix so that they are told apart from standard scripts."
            })
            .note(markup! {
                "Rename the script to start with X, Y or Z."
            }),
            Naming::Header => RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This script has no header comment in its first three lines."
                },
            )
            .note(markup! {
                "A header says what the script is for."
            })
            .note(markup! {
                "Add a comment on one of the first three lines."
            }),
        })
    }
}
