use crate::options::NoHardCodedSchemaOptions;
use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;
use crate::utils::sql_findings;

declare_lint_rule! {
    /// Disallow a schema or folder name written in SQL text.
    ///
    /// A schema or folder name that is written in the statement ties it to one environment. The rule reports the vendor's
    /// default schema written in front of a table (`X3.table`) and every name of the `folderNames` option, which is empty
    /// by default.
    ///
    /// The SQL text is assembled from the literal pieces of the statement and, when it names a variable, every
    /// assignment to that variable before the statement in the same unit, from the last one that sets it afresh.
    ///
    /// There is no fix.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE
    /// Local Char QUERY(300)
    /// QUERY = "select a from X3.ORDERS"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local Char QUERY(300)
    /// QUERY = "select a from ORDERS"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    /// ## Options
    ///
    /// ### `folderNames`
    ///
    /// The schema and folder names that must not be written in SQL, compared as whole names without regard to case.
    ///
    /// ```json,options
    /// {
    ///     "options": {
    ///         "folderNames": ["SEEDLIVE"]
    ///     }
    /// }
    /// ```
    ///
    /// ```src,expect_diagnostic,use_options
    /// Subprog SAMPLE
    /// Local Char QUERY(300)
    /// QUERY = "select a from SEEDLIVE.dbo.ORDERS"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    pub NoHardCodedSchema {
        version: "next",
        name: "noHardCodedSchema",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

impl Rule for NoHardCodedSchema {
    type Query = Semantic<L4gRoot>;
    type State = TextRange;
    type Signals = Box<[Self::State]>;
    type Options = NoHardCodedSchemaOptions;

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let names: Vec<&str> = ctx.options().folder_names.iter().map(|n| &**n).collect();
        sql_findings(ctx.model(), |_, view| {
            view.default_schema_prefix() || view.names_used(&names).is_some()
        })
    }

    fn diagnostic(_: &RuleContext<Self>, range: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "A schema or folder name is written in this SQL text."
                },
            )
            .note(markup! {
                "A literal schema or folder name ties the statement to one environment."
            })
            .note(markup! {
                "Take the schema or folder from the folder variable of the platform, not from a literal."
            }),
        )
    }
}
