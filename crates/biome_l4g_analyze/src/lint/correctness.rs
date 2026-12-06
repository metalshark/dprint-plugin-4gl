use biome_analyze::declare_lint_group;

pub mod no_dead_code;
pub mod no_scalar_indexing;
pub mod no_unguarded_division;
pub mod no_unreachable_cleanup;
pub mod use_fstat_after_write;
pub mod use_fstat_check;
pub mod use_input_validation;
pub mod use_rollback_on_trbegin;
pub mod use_where_on_update_delete;

declare_lint_group! {
    pub Correctness {
        name: "correctness",
        rules: [
            self::no_dead_code::NoDeadCode,
            self::no_scalar_indexing::NoScalarIndexing,
            self::no_unguarded_division::NoUnguardedDivision,
            self::no_unreachable_cleanup::NoUnreachableCleanup,
            self::use_fstat_after_write::UseFstatAfterWrite,
            self::use_fstat_check::UseFstatCheck,
            self::use_input_validation::UseInputValidation,
            self::use_rollback_on_trbegin::UseRollbackOnTrbegin,
            self::use_where_on_update_delete::UseWhereOnUpdateDelete,
        ]
    }
}
