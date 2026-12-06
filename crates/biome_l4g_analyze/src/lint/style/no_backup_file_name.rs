use biome_analyze::{Ast, Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;
use regex::Regex;
use std::sync::LazyLock;

use crate::utils::file_start_range;

static BACKUP_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(_(?:old|bkp|bak|copy)|\.(?:old|bak)|_\d{6,8}\b|-\d{8}\b)").unwrap()
});

declare_lint_rule! {
    /// Disallow a backup or old copy kept as a script.
    ///
    /// Copies named with an `old`, `bkp`, `bak` or `copy` suffix, or with a date suffix, are read as live code by the next person and by
    /// any tool that reads the source folder. The version history keeps the old text.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic,file=zreport_old.src
    /// Local Integer COUNT
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src,file=zreport.src
    /// Local Integer COUNT
    /// ```
    ///
    pub NoBackupFileName {
        version: "next",
        name: "noBackupFileName",
        language: "l4g",
        recommended: true,
        severity: Severity::Information,
    }
}

impl Rule for NoBackupFileName {
    type Query = Ast<L4gRoot>;
    type State = TextRange;
    type Signals = Option<Self::State>;
    type Options = ();

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let name = ctx.file_path().file_name()?;
        BACKUP_NAME
            .is_match(name)
            .then(|| file_start_range(ctx.query()))
    }

    fn diagnostic(ctx: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        let name = ctx.file_path().file_name()?;
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "The file name "<Emphasis>{name}</Emphasis>" looks like a backup or an old copy."
                },
            )
            .note(markup! {
                "A copy is read as live code by the next person and by tools that read the source folder."
            })
            .note(markup! {
                "Delete the copy, or move it out of the source folder if it must be kept."
            }),
        )
    }
}
