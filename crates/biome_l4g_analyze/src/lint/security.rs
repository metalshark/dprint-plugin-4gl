use biome_analyze::declare_lint_group;

pub mod no_cross_database_or_catalog;
pub mod no_direct_x3_write;
pub mod no_dynamic_evalue;
pub mod no_dynamic_table_name;
pub mod no_filter_from_input;
pub mod no_hard_coded_location;
pub mod no_hard_coded_schema;
pub mod no_quoted_input_in_sql;
pub mod no_secret_in_output;
pub mod no_sql_concatenation;
pub mod no_sql_exec;
pub mod no_system_command;
pub mod use_service_access_check;

declare_lint_group! {
    pub Security {
        name: "security",
        rules: [
            self::no_cross_database_or_catalog::NoCrossDatabaseOrCatalog,
            self::no_direct_x3_write::NoDirectX3Write,
            self::no_dynamic_evalue::NoDynamicEvalue,
            self::no_dynamic_table_name::NoDynamicTableName,
            self::no_filter_from_input::NoFilterFromInput,
            self::no_hard_coded_location::NoHardCodedLocation,
            self::no_hard_coded_schema::NoHardCodedSchema,
            self::no_quoted_input_in_sql::NoQuotedInputInSql,
            self::no_secret_in_output::NoSecretInOutput,
            self::no_sql_concatenation::NoSqlConcatenation,
            self::no_sql_exec::NoSqlExec,
            self::no_system_command::NoSystemCommand,
            self::use_service_access_check::UseServiceAccessCheck,
        ]
    }
}
