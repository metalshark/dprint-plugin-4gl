//! The options of the rules that have any. A rule without options has `()`.
//!
//! Each struct reads from JSON in camel case (`{ "maxStatements": 80 }`); an unknown key is an error, and a missing
//! key keeps its default. Setting a list replaces the default list.

use serde::Deserialize;

/// Options of `noDirectX3Write`.
#[derive(Default, Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct NoDirectX3WriteOptions {
    /// Prefixes of the tables that a script may write with SQL, compared at the start of the table name without regard
    /// to case (default: `["Y", "Z"]`).
    pub custom_prefixes: Option<Box<[Box<str>]>>,
}

impl NoDirectX3WriteOptions {
    /// The prefixes of the vendor's custom tables.
    pub const DEFAULT_CUSTOM_PREFIXES: &'static [&'static str] = &["Y", "Z"];

    /// `true` when `table` starts with one of [`Self::custom_prefixes`], or of the default list when none is set.
    pub fn is_custom_table(&self, table: &str) -> bool {
        let starts = |prefix: &str| {
            table
                .get(..prefix.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
        };
        match &self.custom_prefixes {
            Some(prefixes) => prefixes.iter().any(|p| starts(p)),
            None => Self::DEFAULT_CUSTOM_PREFIXES.iter().any(|p| starts(p)),
        }
    }
}

/// Options of `noHardCodedLocation`.
#[derive(Default, Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct NoHardCodedLocationOptions {
    /// Folder names that must not be written as string literals, compared as whole words without regard to case.
    ///
    /// The list is empty by default: folder names belong to one installation.
    pub folder_names: Box<[Box<str>]>,
}

/// Options of `noHardCodedSchema`.
#[derive(Default, Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct NoHardCodedSchemaOptions {
    /// Schema and folder names that must not be written in SQL text, compared as whole names without regard to case.
    ///
    /// The list is empty by default: folder names belong to one installation. The vendor's default schema, `X3`, is
    /// always reported when it is written in front of a table.
    pub folder_names: Box<[Box<str>]>,
}

/// Options of `noLongSqlStatement`.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct NoLongSqlStatementOptions {
    /// The maximum length of an assembled SQL text, in characters (default: 1000).
    pub max_length: u32,
}

impl Default for NoLongSqlStatementOptions {
    fn default() -> Self {
        Self { max_length: 1000 }
    }
}

/// Options of `noLongSubprogram`.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct NoLongSubprogramOptions {
    /// The maximum number of statements allowed in one subprogram (default: 150).
    pub max_statements: u16,
    /// The maximum nesting depth of `If`, `Case`, `While`, `Repeat` and `For` blocks allowed in one subprogram
    /// (default: 5).
    pub max_depth: u16,
}

impl Default for NoLongSubprogramOptions {
    fn default() -> Self {
        Self {
            max_statements: 150,
            max_depth: 5,
        }
    }
}

/// Options of `noSecretInOutput`.
#[derive(Default, Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct NoSecretInOutputOptions {
    /// Names of the subprograms that write a trace, compared without regard to case (default: `["ECR_TRACE"]`).
    pub trace_calls: Option<Box<[Box<str>]>>,
    /// Text that marks a string literal as part of a URL, compared without regard to case (default: `["http://",
    /// "https://"]`). A literal that holds a query-string parameter with a credential-like name (`&Pass=`) is always a
    /// URL.
    pub url_markers: Option<Box<[Box<str>]>>,
}

impl NoSecretInOutputOptions {
    /// The schemes of a URL.
    pub const DEFAULT_URL_MARKERS: &'static [&'static str] = &["http://", "https://"];

    /// `true` when `name` is one of [`Self::trace_calls`], or the default list when none is set.
    pub fn is_trace_call(&self, name: &str) -> bool {
        is_trace_call(self.trace_calls.as_deref(), name)
    }

    /// `true` when `literal` holds one of [`Self::url_markers`], or of the default list when none is set.
    pub fn has_url_marker(&self, literal: &str) -> bool {
        match &self.url_markers {
            Some(markers) => markers.iter().any(|m| contains_ignore_case(literal, m)),
            None => Self::DEFAULT_URL_MARKERS
                .iter()
                .any(|m| contains_ignore_case(literal, m)),
        }
    }
}

/// Options of `noUnguardedTrace`.
#[derive(Default, Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct NoUnguardedTraceOptions {
    /// Names of the subprograms that write a trace, compared without regard to case (default: `["ECR_TRACE"]`).
    pub trace_calls: Option<Box<[Box<str>]>>,
}

impl NoUnguardedTraceOptions {
    /// `true` when `name` is one of [`Self::trace_calls`], or the default list when none is set.
    pub fn is_trace_call(&self, name: &str) -> bool {
        is_trace_call(self.trace_calls.as_deref(), name)
    }
}

/// Options of `noUnkeyedLargeRead`.
#[derive(Default, Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct NoUnkeyedLargeReadOptions {
    /// The tables that count as large, compared without regard to case (default: the vendor's standard transaction and
    /// master tables).
    pub large_tables: Option<Box<[Box<str>]>>,
}

impl NoUnkeyedLargeReadOptions {
    /// Standard tables of the vendor's sales, stock, finance and master data that grow with the business.
    pub const DEFAULT_LARGE_TABLES: &'static [&'static str] = &[
        "SORDER",
        "SORDERQ",
        "SORDERP",
        "SDELIVERY",
        "SDELIVERYD",
        "SINVOICE",
        "GACCDUDATE",
        "ITMMASTER",
        "ITMSALES",
        "BPCUSTOMER",
        "BPADDRESS",
        "CONTACT",
        "STOCK",
        "GACCENTRY",
        "SQUOTE",
        "SQUOTED",
        "PAYMENTH",
        "AOBJTXT",
    ];

    /// `true` when `table` is one of [`Self::large_tables`], or of the default list when none is set.
    pub fn is_large_table(&self, table: &str) -> bool {
        match &self.large_tables {
            Some(tables) => tables.iter().any(|t| t.eq_ignore_ascii_case(table)),
            None => Self::DEFAULT_LARGE_TABLES
                .iter()
                .any(|t| t.eq_ignore_ascii_case(table)),
        }
    }
}

/// Options of `useServiceAccessCheck`.
#[derive(Default, Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct UseServiceAccessCheckOptions {
    /// Names whose presence in a subprogram counts as a check on the caller, the site or the company, matched as
    /// parts of a token without regard to case.
    ///
    /// The default is the platform's user global, `GUSER`. Names of the site's own checks belong to one installation.
    pub check_names: Option<Box<[Box<str>]>>,
}

impl UseServiceAccessCheckOptions {
    /// The platform's user global.
    pub const DEFAULT_CHECK_NAMES: &'static [&'static str] = &["GUSER"];

    /// `true` when `token` holds one of [`Self::check_names`], or of the default list when none is set.
    pub fn is_check(&self, token: &str) -> bool {
        match &self.check_names {
            Some(names) => names.iter().any(|n| contains_ignore_case(token, n)),
            None => Self::DEFAULT_CHECK_NAMES
                .iter()
                .any(|n| contains_ignore_case(token, n)),
        }
    }
}

/// The vendor's standard trace subprogram, the default of the `traceCalls` options.
const DEFAULT_TRACE_CALLS: &[&str] = &["ECR_TRACE"];

fn is_trace_call(names: Option<&[Box<str>]>, name: &str) -> bool {
    match names {
        Some(names) => names.iter().any(|n| n.eq_ignore_ascii_case(name)),
        None => DEFAULT_TRACE_CALLS
            .iter()
            .any(|n| n.eq_ignore_ascii_case(name)),
    }
}

/// `true` when `haystack` holds `needle`, compared without regard to ASCII case.
fn contains_ignore_case(haystack: &str, needle: &str) -> bool {
    let (hay, need) = (haystack.as_bytes(), needle.as_bytes());
    need.is_empty()
        || hay
            .windows(need.len())
            .any(|w| w.eq_ignore_ascii_case(need))
}
