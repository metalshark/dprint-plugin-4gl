use biome_analyze::declare_lint_group;

pub mod no_equals_null;
pub mod no_misspelled_assignment;
pub mod no_swallowed_error;
pub mod no_unassembled_sql;
pub mod use_onerrgo;

declare_lint_group! {
    pub Suspicious {
        name: "suspicious",
        rules: [
            self::no_equals_null::NoEqualsNull,
            self::no_misspelled_assignment::NoMisspelledAssignment,
            self::no_swallowed_error::NoSwallowedError,
            self::no_unassembled_sql::NoUnassembledSql,
            self::use_onerrgo::UseOnerrgo,
        ]
    }
}
