use biome_analyze::declare_lint_group;

pub mod no_backup_file_name;
pub mod no_commented_code;
pub mod no_magic_menu_number;
pub mod no_unused_input;
pub mod no_unused_locals;
pub mod use_script_naming;

declare_lint_group! {
    pub Style {
        name: "style",
        rules: [
            self::no_backup_file_name::NoBackupFileName,
            self::no_commented_code::NoCommentedCode,
            self::no_magic_menu_number::NoMagicMenuNumber,
            self::no_unused_input::NoUnusedInput,
            self::no_unused_locals::NoUnusedLocals,
            self::use_script_naming::UseScriptNaming,
        ]
    }
}
