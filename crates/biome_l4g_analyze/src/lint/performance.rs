use biome_analyze::declare_lint_group;

pub mod no_correlated_subquery;
pub mod no_function_on_column;
pub mod no_leading_like_wildcard;
pub mod no_not_in_subquery;
pub mod no_open_ended_read;
pub mod no_or_across_columns;
pub mod no_read_in_loop;
pub mod no_repeated_read;
pub mod no_sql_select_star;
pub mod no_unbracketed_or;
pub mod no_unguarded_trace;
pub mod no_unkeyed_large_read;
pub mod no_unkeyed_order_by;
pub mod use_sql_row_limit;

declare_lint_group! {
    pub Performance {
        name: "performance",
        rules: [
            self::no_correlated_subquery::NoCorrelatedSubquery,
            self::no_function_on_column::NoFunctionOnColumn,
            self::no_leading_like_wildcard::NoLeadingLikeWildcard,
            self::no_not_in_subquery::NoNotInSubquery,
            self::no_open_ended_read::NoOpenEndedRead,
            self::no_or_across_columns::NoOrAcrossColumns,
            self::no_read_in_loop::NoReadInLoop,
            self::no_repeated_read::NoRepeatedRead,
            self::no_sql_select_star::NoSqlSelectStar,
            self::no_unbracketed_or::NoUnbracketedOr,
            self::no_unguarded_trace::NoUnguardedTrace,
            self::no_unkeyed_large_read::NoUnkeyedLargeRead,
            self::no_unkeyed_order_by::NoUnkeyedOrderBy,
            self::use_sql_row_limit::UseSqlRowLimit,
        ]
    }
}
