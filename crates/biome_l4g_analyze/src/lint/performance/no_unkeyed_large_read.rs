use crate::options::NoUnkeyedLargeReadOptions;
use biome_analyze::{Rule, RuleDiagnostic, context::RuleContext, declare_lint_rule};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_l4g_semantic::UnitId;
use biome_l4g_semantic::events::AliasKind;
use biome_l4g_syntax::syntax_ext::L4gTableAccess;
use biome_l4g_syntax::{AnyL4gForHeader, L4gDatabaseStatement, L4gForStatement, L4gRoot};
use biome_rowan::{AstNode, TextRange};

use crate::services::semantic::Semantic;

pub struct LargeRead {
    range: TextRange,
    verb: &'static str,
    table: String,
}

declare_lint_rule! {
    /// Disallow a `For` or `Filter` with no `Where` on a large table.
    ///
    /// Reading every row of a large standard table on each call is slow and grows with the table. Add a `Where` on the
    /// key, or read through the key with `Read` or `Link`.
    ///
    /// The tables that count as large come from the `largeTables` option. A `Filter` with no `Where` that follows a
    /// `Filter ... Where` on the same alias in the same subprogram resets that filter and is not reported. An alias made
    /// by `Link` is not reported either: the keys and the `Where` of the link already narrow it.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```src,expect_diagnostic
    /// Subprog SAMPLE
    /// Local File SORDER [SOR]
    /// For [SOR]
    /// Next
    /// End
    /// ```
    ///
    /// ### Valid
    ///
    /// ```src
    /// Subprog SAMPLE(KEY)
    /// Value Char KEY
    /// Local File SORDER [SOR]
    /// For [SOR] Where [F:SOR]CODE = KEY
    /// Next
    /// End
    /// ```
    ///
    /// ## Options
    ///
    /// ### `largeTables`
    ///
    /// The tables that count as large, compared without regard to case. Setting the option replaces the default list of
    /// the vendor's standard sales, stock, finance and master tables.
    ///
    /// ```json,options
    /// {
    ///     "options": {
    ///         "largeTables": ["WIDGET"]
    ///     }
    /// }
    /// ```
    ///
    /// ```src,expect_diagnostic,use_options
    /// Subprog SAMPLE
    /// Local File WIDGET [WID]
    /// For [WID]
    /// Next
    /// End
    /// ```
    ///
    pub NoUnkeyedLargeRead {
        version: "next",
        name: "noUnkeyedLargeRead",
        language: "l4g",
        recommended: true,
        severity: Severity::Warning,
    }
}

impl Rule for NoUnkeyedLargeRead {
    type Query = Semantic<L4gRoot>;
    type State = LargeRead;
    type Signals = Box<[Self::State]>;
    type Options = NoUnkeyedLargeReadOptions;

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let flow = ctx.flow();
        let model = ctx.model();
        let options = ctx.options();
        let mut found = Vec::new();
        // The aliases a `Filter ... Where` has been set on, per unit.
        let mut filtered: Vec<(usize, String)> = Vec::new();
        for (index, entry) in flow.entries.iter().enumerate() {
            let (alias, verb, range, has_where) =
                if let Some(statement) = L4gForStatement::cast_ref(&entry.node) {
                    let Ok(AnyL4gForHeader::L4gForKeyHeader(header)) = statement.header() else {
                        continue;
                    };
                    let Some(alias) = statement.key_alias() else {
                        continue;
                    };
                    let start = entry.range.start();
                    let end = header.syntax().text_trimmed_range().end();
                    (
                        alias,
                        "For",
                        TextRange::new(start, end.max(start)),
                        header.clauses().where_clause().is_some(),
                    )
                } else if let Some(statement) = L4gDatabaseStatement::cast_ref(&entry.node) {
                    if flow
                        .table_accesses(index, L4gTableAccess::Read)
                        .all(|t| t.verb != "filter")
                    {
                        continue;
                    }
                    let Some(alias) = statement.alias() else {
                        continue;
                    };
                    (
                        alias,
                        "Filter",
                        entry.range,
                        statement.clauses().where_clause().is_some(),
                    )
                } else {
                    continue;
                };
            let key = (entry.unit, alias.to_ascii_uppercase());
            if verb == "Filter" && has_where {
                filtered.push(key);
                continue;
            }
            if has_where {
                continue;
            }
            if verb == "Filter" && filtered.contains(&key) {
                continue;
            }
            // The alias is the declaration this statement sees, not the last one in the script.
            let unit = UnitId(entry.unit);
            let Some(declaration) = model.alias_at(unit, range.start(), &alias) else {
                continue;
            };
            // A `Link` alias is already narrowed by the keys and the `Where` of the link.
            if declaration.kind == AliasKind::Link {
                continue;
            }
            let Some(tables) = &declaration.resolved else {
                continue;
            };
            if let Some(table) = tables.tables.iter().find(|t| options.is_large_table(t)) {
                found.push(LargeRead {
                    range,
                    verb,
                    table: table.clone(),
                });
            }
        }
        found.into_boxed_slice()
    }

    fn diagnostic(_: &RuleContext<Self>, state: &Self::State) -> Option<RuleDiagnostic> {
        Some(
            RuleDiagnostic::new(
                rule_category!(),
                state.range,
                markup! {
                    <Emphasis>{state.verb}</Emphasis>" on the large table "<Emphasis>{&state.table}</Emphasis>" with no "<Emphasis>"Where"</Emphasis>"."
                },
            )
            .note(markup! {
                "Every row of the table is read."
            })
            .note(markup! {
                "Add a "<Emphasis>"Where"</Emphasis>" on the key, or read through the key with "<Emphasis>"Read"</Emphasis>" or "<Emphasis>"Link"</Emphasis>"."
            }),
        )
    }
}
