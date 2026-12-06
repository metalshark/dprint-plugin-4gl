pub mod complexity;
pub mod correctness;
pub mod nursery;
pub mod performance;
pub mod security;
pub mod style;
pub mod suspicious;

biome_analyze::declare_category! {
    pub Lint {
        kind: Lint,
        language: biome_l4g_syntax::L4gLanguage,
        groups: [
            self::complexity::Complexity,
            self::correctness::Correctness,
            self::nursery::Nursery,
            self::performance::Performance,
            self::security::Security,
            self::style::Style,
            self::suspicious::Suspicious,
        ]
    }
}
