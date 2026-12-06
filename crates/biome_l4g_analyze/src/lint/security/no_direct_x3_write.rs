use crate::options::NoDirectX3WriteOptions;
use crate::sql_checks::SqlView;
use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_semantic::events::ExecsqlKind;
use biome_l4g_syntax::L4gRoot;
use biome_rowan::TextRange;

use crate::services::semantic::Semantic;

declare_lint_rule! {
    /// Disallow a direct SQL write to a standard table.
    ///
    /// A direct write skips the business rules of the product and leaves the audit columns (`UPDDATTIM`, `UPDUSR`,
    /// `UPDTICK`) unset, so the change is invisible to the delta feeds. The rule reports a statement that starts with
    /// `INSERT INTO`, `UPDATE`, `DELETE FROM` or `DELETE` on a table whose name does not start with a custom prefix.
    ///
    /// A table named by a variable piece is not a table name and is not reported here; `noDynamicTableName` reports it.
    ///
    /// The SQL text is assembled from the literal pieces of the statement and, when it names a variable, every
    /// assignment to that variable before the statement in the same unit, from the last one that sets it afresh. A `For ... Sql` loop is not checked.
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
    /// QUERY = "update SORDER set a = 1 where b = 2"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE
    /// Local Char QUERY(300)
    /// QUERY = "update ZONE set a = 1 where b = 2"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    /// ## Options
    ///
    /// ### `customPrefixes`
    ///
    /// The prefixes of the tables a script may write, compared at the start of the table name without regard to case.
    /// Defaults to `["Y", "Z"]`. Setting the option replaces the default list.
    ///
    /// ```json,options
    /// {
    ///     "options": {
    ///         "customPrefixes": ["W"]
    ///     }
    /// }
    /// ```
    ///
    /// ```src,expect_diagnostic,use_options
    /// Subprog SAMPLE
    /// Local Char QUERY(300)
    /// QUERY = "update ZONE set a = 1 where b = 2"
    /// Execsql From "5" Sql QUERY
    /// End
    /// ```
    ///
    pub NoDirectX3Write {
        version: "next",
        name: "noDirectX3Write",
        language: "l4g",
        recommended: true,
        severity: Severity::Error,
    }
}

impl Rule for NoDirectX3Write {
    type Query = Semantic<L4gRoot>;
    type State = (TextRange, String, bool);
    type Signals = Box<[Self::State]>;
    type Options = NoDirectX3WriteOptions;

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let options = ctx.options();
        ctx.model()
            .sql_statements()
            .iter()
            .filter(|s| s.kind == ExecsqlKind::Execsql)
            .filter_map(|s| {
                let write = SqlView::new(&s.text, &s.tokens).direct_write()?;
                (!options.is_custom_table(&write.table)).then_some((
                    s.range,
                    write.table,
                    write.audit_referenced,
                ))
            })
            .collect()
    }

    fn diagnostic(_: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        let (range, table, audit) = state;
        let audit = if *audit {
            "The statement refers to the audit columns."
        } else {
            "The statement does not set the audit columns."
        };
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                *range,
                markup! {
                    "This SQL statement writes the standard table "<Emphasis>{table}</Emphasis>" directly."
                },
            )
            .note(markup! {
                "A direct write skips the business rules of the product. "{audit}
            })
            .note(markup! {
                "Write through the import template or the business object, which sets the audit columns. Use direct SQL only for custom tables."
            }),
        )
    }
}
