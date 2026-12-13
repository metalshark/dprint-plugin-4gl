use biome_analyze::declare_lint_group;

pub mod no_oracle_only_syntax;
pub mod no_sql_server_only_syntax;

declare_lint_group! {
    pub Nursery {
        name: "nursery",
        rules: [
            self::no_oracle_only_syntax::NoOracleOnlySyntax,
            self::no_sql_server_only_syntax::NoSqlServerOnlySyntax,
        ]
    }
}
