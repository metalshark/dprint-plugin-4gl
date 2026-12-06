use crate::options::UseServiceAccessCheckOptions;
use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::{L4gRoot, L4gSubprogStatement, L4gSyntaxKind};
use biome_rowan::{AstNode, TextRange};

use crate::services::semantic::Semantic;

/// Commands that write a file.
const FILE_WRITES: &[&str] = &["wrseq", "putseq", "writeb", "openo", "openio", "delfile"];

declare_lint_rule! {
    /// Require a user, site or company check in a web-service entry that writes.
    ///
    /// A `Subprog` called by a web-service wrapper runs as the service user. Without a check it writes for any site or
    /// company. Check the caller (`GUSER`, and the function profile of the user), the site and the
    /// company before the write, or refuse the call.
    ///
    /// The rule reports a `Subprog` that writes a table, runs a writing `Execsql` or writes a file, when its text names
    /// none of the names set in `checkNames` (default `GUSER`), in any case. The rule reads one script and does not follow the calls.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE
    /// Local File ABCD [ABC]
    /// Write [ABC]
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local File ABCD [ABC]
    /// If GUSER = ""
    ///   Return
    /// Endif
    /// Write [ABC]
    /// End
    /// ```
    ///
    /// ## Options
    ///
    /// ### `checkNames`
    ///
    /// Names whose presence in a subprogram counts as a check, matched as parts of a token without regard to case.
    /// Setting the option replaces the default, `["GUSER"]`.
    ///
    /// ```json,options
    /// {
    ///   "options": {
    ///     "checkNames": ["GUSER", "GSITE"]
    ///   }
    /// }
    /// ```
    ///
    pub UseServiceAccessCheck {
        version: "next",
        name: "useServiceAccessCheck",
        language: "l4g",
        recommended: false,
        severity: Severity::Error,
    }
}

impl Rule for UseServiceAccessCheck {
    type Query = Semantic<L4gRoot>;
    type State = (TextRange, String);
    type Signals = Box<[Self::State]>;
    type Options = UseServiceAccessCheckOptions;

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let flow = ctx.flow();
        let options = ctx.options();
        let mut writes = vec![false; flow.unit_names.len()];
        let mut checked = vec![false; flow.unit_names.len()];
        for (index, entry) in flow.entries.iter().enumerate() {
            writes[entry.unit] |= flow.writes_table(index)
                || flow.execsql_writes(index)
                || flow
                    .command_verb(index)
                    .is_some_and(|verb| FILE_WRITES.contains(&verb));
            checked[entry.unit] |= entry
                .tokens
                .iter()
                .any(|t| options.is_check(t.text_trimmed()));
        }
        let mut found = Vec::new();
        for entry in &flow.entries {
            if !writes[entry.unit] || checked[entry.unit] {
                continue;
            }
            let Some(subprog) = L4gSubprogStatement::cast_ref(&entry.node) else {
                continue;
            };
            if !subprog
                .keyword()
                .is_ok_and(|k| k.kind() == L4gSyntaxKind::SUBPROG_KW)
            {
                continue;
            }
            if let (Some(name), Ok(name_node)) = (subprog.name_text(), subprog.name()) {
                found.push((name_node.syntax().text_trimmed_range(), name));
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
                    "The entry "<Emphasis>{name}</Emphasis>" writes with no user, site or company check."
                },
            )
            .note(markup! {
                "A subprogram called by a web-service wrapper runs as the service user, so without a check it writes for any site or company."
            })
            .note(markup! {
                "Check the caller (for example GUSER), the site and the company before the write, or refuse the call."
            }),
        )
    }
}
