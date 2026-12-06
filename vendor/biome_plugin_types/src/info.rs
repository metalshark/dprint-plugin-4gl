use serde::{Deserialize, Serialize};

use crate::Severity;

/// The input of `get_lint_info`: the extension version that the host speaks.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct LintInfoRequest {
    /// The extension version that the answer must use.
    version: u32,
}

impl LintInfoRequest {
    /// Creates a request for the answer in extension version `version`.
    #[must_use]
    pub const fn new(version: u32) -> Self {
        Self { version }
    }

    /// Returns the extension version.
    pub const fn version(&self) -> u32 {
        self.version
    }
}

/// Static information about the language and rules of a plugin, returned by
/// `get_lint_info` once after the plugin loads.
///
/// File extensions and file names come from dprint's
/// `get_config_file_matching`, not from this type.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct LintInfo {
    /// The number of additive changes since the extension version began.
    /// Shown to users, never checked.
    #[serde(default)]
    minor: u32,
    /// The language identifier, such as `toml`: a lower-case letter followed by
    /// 1 to 31 lower-case letters, digits or `-`.
    language_id: String,
    /// The name of the language shown to users, such as `TOML`.
    display_name: String,
    /// Globs of files that the plugin claims but that are processed only when
    /// `files.includes` lists them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    opt_in_includes: Vec<String>,
    /// The Biome settings that the host sends as plugin options when the user
    /// sets them. Defaults to none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    global_keys: Vec<GlobalKey>,
    /// A JSON Schema (draft-07) of the plugin options. The host accepts at most
    /// 256 KiB and local `$ref` only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    options_schema: Option<serde_json::Value>,
    /// The lint rules and assist actions of the plugin. Defaults to none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    rules: Vec<RuleInfo>,
    /// A URL pattern for the documentation of a rule without a `docsLink`.
    /// The host replaces `{group}` with the group and `{rule}` with the rule
    /// name, such as `https://example.com/rules/{group}/{rule}`. A pattern
    /// with neither placeholder loads with a warning.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    docs_base: Option<String>,
    /// The guest memory needed per byte of input by `lint`, `fix_all` and
    /// `debug_tree`, and by formatting when `formatMemoryPerInputByte` is
    /// missing. Defaults to 64.
    #[serde(default = "default_memory_per_input_byte")]
    memory_per_input_byte: u32,
    /// The guest memory needed per byte of input by `format`,
    /// `format_range` and `debug_formatter_ir`, when it differs from
    /// `memoryPerInputByte`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    format_memory_per_input_byte: Option<u32>,
    /// The size in bytes of the stack that the guest keeps in its linear
    /// memory. The host uses it to tell a stack overflow from other traps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    shadow_stack_bytes: Option<u32>,
    /// The URL where users report problems with the plugin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    report_url: Option<String>,
    /// Host features that the plugin needs. Extension version 1 defines no
    /// values. A host that lacks a listed feature still formats with the
    /// plugin, and reports an error instead of linting.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    requires: Vec<String>,
}

const fn default_memory_per_input_byte() -> u32 {
    64
}

impl LintInfo {
    /// Creates the information of a language with no rules.
    #[must_use]
    pub fn new(language_id: impl Into<String>, display_name: impl Into<String>) -> Self {
        Self {
            minor: 0,
            language_id: language_id.into(),
            display_name: display_name.into(),
            opt_in_includes: Vec::new(),
            global_keys: Vec::new(),
            options_schema: None,
            rules: Vec::new(),
            docs_base: None,
            memory_per_input_byte: default_memory_per_input_byte(),
            format_memory_per_input_byte: None,
            shadow_stack_bytes: None,
            report_url: None,
            requires: Vec::new(),
        }
    }

    /// Sets the number of additive changes since the extension version began.
    #[must_use]
    pub const fn with_minor(mut self, minor: u32) -> Self {
        self.minor = minor;
        self
    }

    /// Sets the globs of files processed only when `files.includes` lists them.
    #[must_use]
    pub fn with_opt_in_includes(mut self, opt_in_includes: Vec<String>) -> Self {
        self.opt_in_includes = opt_in_includes;
        self
    }

    /// Sets the Biome settings that the host sends as plugin options.
    #[must_use]
    pub fn with_global_keys(mut self, global_keys: Vec<GlobalKey>) -> Self {
        self.global_keys = global_keys;
        self
    }

    /// Sets the JSON Schema of the plugin options.
    #[must_use]
    pub fn with_options_schema(mut self, options_schema: serde_json::Value) -> Self {
        self.options_schema = Some(options_schema);
        self
    }

    /// Sets the rules of the plugin.
    #[must_use]
    pub fn with_rules(mut self, rules: Vec<RuleInfo>) -> Self {
        self.rules = rules;
        self
    }

    /// Sets the URL pattern for the documentation of a rule without a link.
    #[must_use]
    pub fn with_docs_base(mut self, docs_base: impl Into<String>) -> Self {
        self.docs_base = Some(docs_base.into());
        self
    }

    /// Sets the guest memory needed per byte of input by analysis, and by
    /// formatting unless [`Self::with_format_memory_per_input_byte`] is set.
    #[must_use]
    pub const fn with_memory_per_input_byte(mut self, memory_per_input_byte: u32) -> Self {
        self.memory_per_input_byte = memory_per_input_byte;
        self
    }

    /// Sets the guest memory needed per byte of input by formatting.
    #[must_use]
    pub const fn with_format_memory_per_input_byte(mut self, bytes: u32) -> Self {
        self.format_memory_per_input_byte = Some(bytes);
        self
    }

    /// Sets the size of the stack that the guest keeps in its linear memory.
    #[must_use]
    pub const fn with_shadow_stack_bytes(mut self, shadow_stack_bytes: u32) -> Self {
        self.shadow_stack_bytes = Some(shadow_stack_bytes);
        self
    }

    /// Sets the URL where users report problems with the plugin.
    #[must_use]
    pub fn with_report_url(mut self, report_url: impl Into<String>) -> Self {
        self.report_url = Some(report_url.into());
        self
    }

    /// Sets the host features that the plugin needs.
    #[must_use]
    pub fn with_requires(mut self, requires: Vec<String>) -> Self {
        self.requires = requires;
        self
    }

    /// Returns the number of additive changes since the extension version
    /// began.
    pub const fn minor(&self) -> u32 {
        self.minor
    }

    /// Returns the language identifier, such as `toml`.
    pub fn language_id(&self) -> &str {
        &self.language_id
    }

    /// Returns the name of the language shown to users.
    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    /// Returns the globs of files processed only when `files.includes` lists
    /// them.
    pub fn opt_in_includes(&self) -> &[String] {
        &self.opt_in_includes
    }

    /// Returns the Biome settings that the host sends as plugin options.
    pub fn global_keys(&self) -> &[GlobalKey] {
        &self.global_keys
    }

    /// Returns the JSON Schema of the plugin options.
    pub fn options_schema(&self) -> Option<&serde_json::Value> {
        self.options_schema.as_ref()
    }

    /// Returns the rules of the plugin.
    pub fn rules(&self) -> &[RuleInfo] {
        &self.rules
    }

    /// Returns the URL pattern for the documentation of a rule without a link.
    pub fn docs_base(&self) -> Option<&str> {
        self.docs_base.as_deref()
    }

    /// Returns the guest memory needed per byte of input by analysis.
    pub const fn memory_per_input_byte(&self) -> u32 {
        self.memory_per_input_byte
    }

    /// Returns the guest memory needed per byte of input by formatting.
    pub const fn format_memory_per_input_byte(&self) -> u32 {
        match self.format_memory_per_input_byte {
            Some(bytes) => bytes,
            None => self.memory_per_input_byte,
        }
    }

    /// Returns the size of the stack that the guest keeps in its linear
    /// memory.
    pub const fn shadow_stack_bytes(&self) -> Option<u32> {
        self.shadow_stack_bytes
    }

    /// Returns the URL where users report problems with the plugin.
    pub fn report_url(&self) -> Option<&str> {
        self.report_url.as_deref()
    }

    /// Returns the host features that the plugin needs.
    pub fn requires(&self) -> &[String] {
        &self.requires
    }
}

/// A Biome setting with no dprint global key, which the host sends as a
/// plugin option when the user sets it.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum GlobalKey {
    /// `formatter.trailingNewline`.
    TrailingNewline,
    /// `formatter.formatWithErrors`.
    FormatWithErrors,
}

/// Information about one lint rule or assist action of a plugin.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct RuleInfo {
    /// Whether this is a lint rule or an assist action. Defaults to `lint`.
    #[serde(default)]
    kind: RuleKind,
    /// The group of the rule, such as `correctness`.
    group: String,
    /// The name of the rule in camelCase, such as `noUnusedVariables`.
    name: String,
    /// The default severity of the rule's diagnostics.
    severity: Severity,
    /// Whether the rule is enabled by default. Defaults to `false`.
    #[serde(default)]
    recommended: bool,
    /// The kind of fix that the rule offers. Defaults to `none`.
    #[serde(default)]
    fix: FixKind,
    /// The plugin version that added the rule.
    version: String,
    /// A one-line summary of what the rule reports.
    summary: String,
    /// The URL of the documentation of the rule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    docs_link: Option<String>,
}

impl RuleInfo {
    /// Creates the information of a rule that is not recommended and has no
    /// fix.
    #[must_use]
    pub fn new(
        group: impl Into<String>,
        name: impl Into<String>,
        severity: Severity,
        version: impl Into<String>,
        summary: impl Into<String>,
    ) -> Self {
        Self {
            kind: RuleKind::Lint,
            group: group.into(),
            name: name.into(),
            severity,
            recommended: false,
            fix: FixKind::None,
            version: version.into(),
            summary: summary.into(),
            docs_link: None,
        }
    }

    /// Sets whether this is a lint rule or an assist action.
    #[must_use]
    pub const fn with_kind(mut self, kind: RuleKind) -> Self {
        self.kind = kind;
        self
    }

    /// Sets whether the rule is enabled by default.
    #[must_use]
    pub const fn with_recommended(mut self, recommended: bool) -> Self {
        self.recommended = recommended;
        self
    }

    /// Sets the kind of fix that the rule offers.
    #[must_use]
    pub const fn with_fix(mut self, fix: FixKind) -> Self {
        self.fix = fix;
        self
    }

    /// Sets the URL of the documentation of the rule.
    #[must_use]
    pub fn with_docs_link(mut self, docs_link: impl Into<String>) -> Self {
        self.docs_link = Some(docs_link.into());
        self
    }

    /// Returns whether this is a lint rule or an assist action.
    pub const fn kind(&self) -> RuleKind {
        self.kind
    }

    /// Returns the group of the rule, such as `correctness`.
    pub fn group(&self) -> &str {
        &self.group
    }

    /// Returns the name of the rule, such as `noUnusedVariables`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the default severity of the rule.
    pub const fn severity(&self) -> Severity {
        self.severity
    }

    /// Returns whether the rule is enabled by default.
    pub const fn recommended(&self) -> bool {
        self.recommended
    }

    /// Returns the kind of fix that the rule offers.
    pub const fn fix(&self) -> FixKind {
        self.fix
    }

    /// Returns the plugin version that added the rule.
    pub fn version(&self) -> &str {
        &self.version
    }

    /// Returns the one-line summary of the rule.
    pub fn summary(&self) -> &str {
        &self.summary
    }

    /// Returns the URL of the documentation of the rule.
    pub fn docs_link(&self) -> Option<&str> {
        self.docs_link.as_deref()
    }
}

/// Whether a `RuleInfo` describes a lint rule or an assist action. Defaults
/// to `lint`.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum RuleKind {
    /// A lint rule: reports problems, configured under `linter`. Its
    /// diagnostics use the category `lint/<group>/<rule>`.
    #[default]
    Lint,
    /// An assist action: offers code changes that are not problems, such as
    /// sorting, configured under `assist`. Its diagnostics use the category
    /// `assist/<group>/<action>`.
    Assist,
}

/// The kind of fix that a rule offers. Defaults to `none`.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum FixKind {
    /// The rule has no fix.
    #[default]
    None,
    /// The fix never changes the meaning of the code.
    Safe,
    /// The fix may change the meaning of the code.
    Unsafe,
}

#[cfg(test)]
#[path = "info.tests.rs"]
mod tests;
