use biome_analyze::declare_lint_group;

pub mod no_long_sql_statement;
pub mod no_long_subprogram;

declare_lint_group! {
    pub Complexity {
        name: "complexity",
        rules: [
            self::no_long_sql_statement::NoLongSqlStatement,
            self::no_long_subprogram::NoLongSubprogram,
        ]
    }
}
