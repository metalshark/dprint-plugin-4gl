//! The lint rules as the plugin offers them, and the `linter` key of the plugin options that turns them on and off.
//!
//! The rules are those of `biome_l4g_analyze`, read once from its registry. The `linter` key has the shape of
//! Biome's own `linter` settings:
//!
//! ```json
//! {
//!   "linter": {
//!     "rules": {
//!       "recommended": true,
//!       "style": "off",
//!       "security": {
//!         "noSqlExec": "warn",
//!         "noHardCodedLocation": { "level": "error", "options": { "folderNames": ["DATA"] } }
//!       }
//!     }
//!   }
//! }
//! ```
//!
//! A rule set by name wins over its group, and a group set to a level wins over `recommended`. Without either, the
//! recommended rules run (`recommended: false` turns them off). The levels are Biome's: `off`, `on` (the rule's own
//! severity), `info`, `warn` and `error`.
//!
//! dprint does not lint, so it only checks that `linter` is an object. Every other problem in it is a structured
//! [`ConfigIssue`] (the `get_config_issues` export), and [`parse_linter`] skips the part that is wrong, so a typo in
//! one rule never stops the formatter or the other rules.

use biome_analyze::options::RuleOptions;
use biome_analyze::{
  AnalyzerConfiguration, AnalyzerRules, FixKind, GroupCategory, Queryable, RegistryVisitor, Rule, RuleGroup, RuleKey,
};
use biome_diagnostics::{Category, Severity};
use biome_l4g_analyze::options::{
  NoDirectX3WriteOptions, NoHardCodedLocationOptions, NoHardCodedSchemaOptions, NoLongSqlStatementOptions,
  NoLongSubprogramOptions, NoSecretInOutputOptions, NoUnguardedTraceOptions, NoUnkeyedLargeReadOptions,
  UseServiceAccessCheckOptions,
};
use biome_l4g_syntax::L4gLanguage;
use biome_plugin_types::ConfigIssue;
use dprint_core::configuration::{ConfigKeyMap, ConfigKeyValue};
use serde::de::DeserializeOwned;
use std::sync::LazyLock;

/// The key of the lint settings in the plugin options.
pub const LINTER_KEY: &str = "linter";

/// One lint rule of `biome_l4g_analyze`.
#[derive(Debug)]
pub struct RuleEntry {
  pub group: &'static str,
  pub name: &'static str,
  pub recommended: bool,
  pub severity: Severity,
  pub fix_kind: FixKind,
  /// The version in the rule's metadata (`next` until a release names it).
  pub version: &'static str,
  /// The rule's documentation; its first line is the summary.
  pub docs: &'static str,
  /// `lint/<group>/<rule>`, with the link to the rule's heading in the analyzer README.
  pub category: &'static Category,
}

/// A rule is its group and name.
impl PartialEq for RuleEntry {
  fn eq(&self, other: &Self) -> bool {
    (self.group, self.name) == (other.group, other.name)
  }
}

impl RuleEntry {
  /// The first line of the rule's documentation.
  pub fn summary(&self) -> &'static str {
    self
      .docs
      .lines()
      .map(str::trim)
      .find(|line| !line.is_empty())
      .unwrap_or_default()
  }
}

/// Every rule, in the registry's order (by group, then by name).
pub fn rules() -> &'static [RuleEntry] {
  static RULES: LazyLock<Vec<RuleEntry>> = LazyLock::new(|| {
    let mut collector = Collector(Vec::new());
    biome_l4g_analyze::visit_registry(&mut collector);
    collector.0
  });
  &RULES
}

/// The rule `group/name`.
pub fn find_rule(group: &str, name: &str) -> Option<&'static RuleEntry> {
  rules().iter().find(|rule| rule.group == group && rule.name == name)
}

/// The names of the groups, in order.
pub fn groups() -> Vec<&'static str> {
  let mut groups: Vec<_> = rules().iter().map(|rule| rule.group).collect();
  groups.dedup();
  groups
}

struct Collector(Vec<RuleEntry>);

impl RegistryVisitor<L4gLanguage> for Collector {
  fn record_category<C: GroupCategory<Language = L4gLanguage>>(&mut self) {
    C::record_groups(self);
  }

  fn record_rule<R>(&mut self)
  where
    R: Rule<Query: Queryable<Language = L4gLanguage, Output: Clone>> + 'static,
  {
    let group = <R::Group as RuleGroup>::NAME;
    let metadata = R::METADATA;
    let category = format!("lint/{group}/{}", metadata.name)
      .parse::<&'static Category>()
      .ok();
    // Every rule's category is in the patched category table (patches/README.md); a test checks it.
    let Some(category) = category else {
      return;
    };
    self.0.push(RuleEntry {
      group,
      name: metadata.name,
      recommended: metadata.recommended,
      severity: metadata.severity,
      fix_kind: metadata.fix_kind,
      version: metadata.version,
      docs: metadata.docs,
      category,
    });
  }
}

/// Reads the options of `rule` from JSON. `None` when the rule takes no options.
pub fn rule_options(rule: &str, value: &serde_json::Value) -> Option<Result<RuleOptions, String>> {
  fn read<O: DeserializeOwned + Send + Sync + 'static>(value: &serde_json::Value) -> Result<RuleOptions, String> {
    O::deserialize(value)
      .map(|options| RuleOptions::new(options, None))
      .map_err(|error| error.to_string())
  }
  Some(match rule {
    "noDirectX3Write" => read::<NoDirectX3WriteOptions>(value),
    "noHardCodedLocation" => read::<NoHardCodedLocationOptions>(value),
    "noHardCodedSchema" => read::<NoHardCodedSchemaOptions>(value),
    "noLongSqlStatement" => read::<NoLongSqlStatementOptions>(value),
    "noLongSubprogram" => read::<NoLongSubprogramOptions>(value),
    "noSecretInOutput" => read::<NoSecretInOutputOptions>(value),
    "noUnguardedTrace" => read::<NoUnguardedTraceOptions>(value),
    "noUnkeyedLargeRead" => read::<NoUnkeyedLargeReadOptions>(value),
    "useServiceAccessCheck" => read::<UseServiceAccessCheckOptions>(value),
    _ => return None,
  })
}

/// A rule level, as Biome writes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
  Off,
  /// The rule's own severity.
  On,
  Info,
  Warn,
  Error,
}

impl Level {
  pub const NAMES: [&'static str; 5] = ["off", "on", "info", "warn", "error"];

  fn parse(text: &str) -> Option<Self> {
    Some(match text {
      "off" => Self::Off,
      "on" => Self::On,
      "info" => Self::Info,
      "warn" => Self::Warn,
      "error" => Self::Error,
      _ => return None,
    })
  }

  /// The severity of a diagnostic at this level, `None` when the rule is off.
  pub fn severity(self, rule: &RuleEntry) -> Option<Severity> {
    match self {
      Self::Off => None,
      Self::On => Some(rule.severity),
      Self::Info => Some(Severity::Information),
      Self::Warn => Some(Severity::Warning),
      Self::Error => Some(Severity::Error),
    }
  }
}

/// The setting of one rule.
#[derive(Clone, Debug, PartialEq)]
struct RuleSetting {
  rule: &'static RuleEntry,
  level: Level,
  options: Option<serde_json::Value>,
}

/// The setting of one group.
#[derive(Clone, Debug, PartialEq)]
struct GroupSetting {
  group: &'static str,
  level: Option<Level>,
  recommended: Option<bool>,
}

/// The `linter` key, read: what is wrong in it is left out (and reported by [`parse_linter`]).
#[derive(Clone, Debug, Default)]
pub struct LinterSettings {
  recommended: Option<bool>,
  groups: Vec<GroupSetting>,
  rules: Vec<RuleSetting>,
  // Biome shares the typed options across clones. Selection and severity remain per request.
  pub(crate) analyzer: AnalyzerConfiguration,
}

impl PartialEq for LinterSettings {
  fn eq(&self, other: &Self) -> bool {
    // The analyzer compares its shared rules by address. Compare the original settings by value.
    self.recommended == other.recommended && self.groups == other.groups && self.rules == other.rules
  }
}

/// A rule that runs, with its severity and options.
#[derive(Clone, Debug)]
pub struct EnabledRule {
  pub rule: &'static RuleEntry,
  pub severity: Severity,
  pub options: Option<serde_json::Value>,
}

impl LinterSettings {
  /// The level of `rule`: its own setting, else its group's level, else on when it is recommended and
  /// `recommended` is not turned off.
  pub fn level(&self, rule: &'static RuleEntry) -> Level {
    if let Some(setting) = self.rule_setting(rule) {
      return setting.level;
    }
    let group = self.groups.iter().find(|group| group.group == rule.group);
    if let Some(level) = group.and_then(|group| group.level) {
      return level;
    }
    let recommended = group
      .and_then(|group| group.recommended)
      .or(self.recommended)
      .unwrap_or(true);
    if recommended && rule.recommended {
      Level::On
    } else {
      Level::Off
    }
  }

  /// The options set for `rule`.
  pub fn options(&self, rule: &'static RuleEntry) -> Option<&serde_json::Value> {
    self.rule_setting(rule).and_then(|setting| setting.options.as_ref())
  }

  /// `rule` with its severity and options, or `None` when it is off.
  pub fn enabled(&self, rule: &'static RuleEntry) -> Option<EnabledRule> {
    let severity = self.level(rule).severity(rule)?;
    Some(EnabledRule {
      rule,
      severity,
      options: self.options(rule).cloned(),
    })
  }

  fn rule_setting(&self, rule: &'static RuleEntry) -> Option<&RuleSetting> {
    self.rules.iter().find(|setting| setting.rule == rule)
  }
}

/// Reads the `linter` key, and lists what is wrong in it.
pub fn parse_linter(value: &ConfigKeyValue) -> (LinterSettings, Vec<ConfigIssue>) {
  let mut reader = Reader::default();
  let path = [LINTER_KEY];
  if let Some(linter) = reader.object(&path, value) {
    for (key, value) in linter {
      match key.as_str() {
        "rules" => reader.rules(value),
        _ => reader.unknown(&path, key, &["rules"]),
      }
    }
  }
  reader.settings.analyzer = AnalyzerConfiguration::default().with_rules(reader.options);
  (reader.settings, reader.issues)
}

/// The issues of the `linter` key of the plugin options.
pub fn linter_issues(config: &ConfigKeyMap) -> Vec<ConfigIssue> {
  config
    .get(LINTER_KEY)
    .map_or_else(Vec::new, |value| parse_linter(value).1)
}

#[derive(Default)]
struct Reader {
  options: AnalyzerRules,
  settings: LinterSettings,
  issues: Vec<ConfigIssue>,
}

impl Reader {
  fn issue(&mut self, path: &[&str], message: impl Into<String>) {
    self.push(new_issue(path, message));
  }

  fn push(&mut self, issue: ConfigIssue) {
    self.issues.push(issue);
  }

  fn unknown(&mut self, path: &[&str], key: &str, known: &[&str]) {
    let known: Vec<String> = known.iter().map(|key| (*key).to_string()).collect();
    let issue = new_issue(path, format!("unknown key `{key}`"));
    self.push(with_suggestion(issue, key, &known).with_known_keys(known));
  }

  fn object<'a>(&mut self, path: &[&str], value: &'a ConfigKeyValue) -> Option<&'a ConfigKeyMap> {
    match value {
      ConfigKeyValue::Object(map) => Some(map),
      _ => {
        self.issue(path, "expected an object");
        None
      }
    }
  }

  fn bool(&mut self, path: &[&str], value: &ConfigKeyValue) -> Option<bool> {
    match value {
      ConfigKeyValue::Bool(flag) => Some(*flag),
      _ => {
        self.issue(path, "expected `true` or `false`");
        None
      }
    }
  }

  fn level(&mut self, path: &[&str], value: &ConfigKeyValue) -> Option<Level> {
    let level = match value {
      ConfigKeyValue::String(text) => Level::parse(text),
      _ => None,
    };
    if level.is_none() {
      self.push(
        new_issue(path, format!("expected a level: {}", quoted(&Level::NAMES)))
          .with_hint("Write \"off\" to turn the rule off."),
      );
    }
    level
  }

  fn rules(&mut self, value: &ConfigKeyValue) {
    let path = [LINTER_KEY, "rules"];
    let Some(rules) = self.object(&path, value) else {
      return;
    };
    let groups = groups();
    for (key, value) in rules {
      if key == "recommended" {
        self.settings.recommended = self.bool(&[LINTER_KEY, "rules", "recommended"], value);
      } else if let Some(group) = groups.iter().find(|group| **group == key) {
        self.group(group, value);
      } else {
        let mut known = vec!["recommended"];
        known.extend(&groups);
        self.unknown(&path, key, &known);
      }
    }
  }

  fn group(&mut self, group: &'static str, value: &ConfigKeyValue) {
    let path = [LINTER_KEY, "rules", group];
    let mut setting = GroupSetting {
      group,
      level: None,
      recommended: None,
    };
    match value {
      ConfigKeyValue::String(_) => setting.level = self.level(&path, value),
      ConfigKeyValue::Object(map) => {
        for (key, value) in map {
          if key == "recommended" {
            setting.recommended = self.bool(&[LINTER_KEY, "rules", group, "recommended"], value);
          } else if let Some(rule) = find_rule(group, key) {
            self.rule(rule, value);
          } else {
            let mut known = vec!["recommended"];
            known.extend(rules().iter().filter(|rule| rule.group == group).map(|rule| rule.name));
            self.unknown(&path, key, &known);
          }
        }
      }
      _ => {
        self.issue(&path, "expected a level or an object of rules");
      }
    }
    self.settings.groups.push(setting);
  }

  fn rule(&mut self, rule: &'static RuleEntry, value: &ConfigKeyValue) {
    let path = [LINTER_KEY, "rules", rule.group, rule.name];
    let (level, options) = match value {
      ConfigKeyValue::Object(map) => {
        let mut level = Some(Level::On);
        let mut options = None;
        for (key, value) in map {
          match key.as_str() {
            "level" => level = self.level(&[LINTER_KEY, "rules", rule.group, rule.name, "level"], value),
            "options" => options = self.options(rule, value),
            _ => self.unknown(&path, key, &["level", "options"]),
          }
        }
        (level, options)
      }
      _ => (self.level(&path, value), None),
    };
    if let Some(level) = level {
      let options = options.map(|(json, typed)| {
        self.options.push_rule(RuleKey::new(rule.group, rule.name), typed);
        json
      });
      self.settings.rules.push(RuleSetting { rule, level, options });
    }
  }

  fn options(&mut self, rule: &'static RuleEntry, value: &ConfigKeyValue) -> Option<(serde_json::Value, RuleOptions)> {
    let path = [LINTER_KEY, "rules", rule.group, rule.name, "options"];
    let json = serde_json::to_value(value).unwrap_or_default();
    match rule_options(rule.name, &json) {
      None => {
        self.issue(&path, format!("the rule `{}` has no options", rule.name));
        None
      }
      Some(Err(message)) => {
        let known = expected_keys(&message);
        let issue = new_issue(&path, &message);
        let issue = match message.split('`').nth(1) {
          Some(key) => with_suggestion(issue, key, &known),
          None => issue,
        };
        self.push(issue.with_known_keys(known));
        None
      }
      Some(Ok(typed)) => Some((json, typed)),
    }
  }
}

/// An error at `path`. The host prints the message as a sentence, followed by the hint and the known keys, so it ends
/// with a full stop.
fn new_issue(path: &[&str], message: impl Into<String>) -> ConfigIssue {
  let path = path.iter().map(|segment| (*segment).to_string()).collect();
  let mut message = message.into();
  if !message.ends_with(['.', '?', '!']) {
    message.push('.');
  }
  ConfigIssue::new(path, biome_plugin_types::Severity::Error, message)
}

/// `issue` with a "Did you mean" hint when one known key is close to `key`: the same but for case, or at most two
/// edits away.
fn with_suggestion(issue: ConfigIssue, key: &str, known: &[String]) -> ConfigIssue {
  let closest = known
    .iter()
    .map(|candidate| (edit_distance(key, candidate), candidate))
    .filter(|(distance, _)| *distance <= 2)
    .min_by_key(|(distance, _)| *distance);
  match closest {
    Some((_, candidate)) => issue.with_hint(format!("Did you mean `{candidate}`?")),
    None => issue,
  }
}

/// The Levenshtein distance between two keys, ignoring ASCII case.
fn edit_distance(a: &str, b: &str) -> usize {
  let b: Vec<char> = b.chars().collect();
  let mut row: Vec<usize> = (0..=b.len()).collect();
  for (i, a) in a.chars().enumerate() {
    let mut previous = row[0];
    row[0] = i + 1;
    for (j, b) in b.iter().enumerate() {
      let current = row[j + 1];
      row[j + 1] = (previous + usize::from(!a.eq_ignore_ascii_case(b)))
        .min(row[j] + 1)
        .min(current + 1);
      previous = current;
    }
  }
  row[b.len()]
}

/// The keys serde names in an "unknown field `x`, expected `a` or `b`" message: every quoted word after the first.
fn expected_keys(message: &str) -> Vec<String> {
  if !message.starts_with("unknown field") {
    return Vec::new();
  }
  message
    .split('`')
    .skip(1)
    .step_by(2)
    .skip(1)
    .map(str::to_string)
    .collect()
}

fn quoted(names: &[&str]) -> String {
  names
    .iter()
    .map(|name| format!("`{name}`"))
    .collect::<Vec<_>>()
    .join(", ")
}

#[cfg(test)]
mod tests {
  use super::*;

  fn object(json: &str) -> ConfigKeyValue {
    serde_json::from_str(json).expect("JSON")
  }

  #[test]
  fn the_catalogue_holds_every_rule_of_the_analyzer_with_its_readme_link() {
    let readme = include_str!("../../biome_l4g_analyze/README.md");
    assert_eq!(rules().len(), readme.matches("\n#### `").count());
    assert_eq!(
      groups(),
      [
        "complexity",
        "correctness",
        "nursery",
        "performance",
        "security",
        "style",
        "suspicious"
      ]
    );
    for rule in rules() {
      assert_eq!(rule.category.name(), format!("lint/{}/{}", rule.group, rule.name));
      let link = rule.category.link().expect("every rule has a link");
      assert_eq!(
        link,
        format!(
          "https://github.com/metalshark/dprint-plugin-4gl/blob/main/crates/biome_l4g_analyze/README.md#{}",
          rule.name.chars().map(|c| c.to_ascii_lowercase()).collect::<String>()
        )
      );
      assert!(readme.contains(&format!("\n#### `{}`\n", rule.name)), "{}", rule.name);
      assert!(!rule.summary().is_empty(), "{}", rule.name);
    }
  }

  /// The rules that read options are the ones the analyzer README says have options.
  #[test]
  fn the_rules_with_options_are_the_ones_the_readme_names() {
    let readme = include_str!("../../biome_l4g_analyze/README.md");
    for rule in rules() {
      let section = readme
        .split(&format!("#### `{}`\n", rule.name))
        .nth(1)
        .and_then(|rest| rest.split("\n#").next())
        .unwrap_or_default();
      let has_options = rule_options(rule.name, &serde_json::json!({})).is_some();
      assert_eq!(section.contains("Has options."), has_options, "{}", rule.name);
      if has_options {
        assert!(
          rule_options(rule.name, &serde_json::json!({})).unwrap().is_ok(),
          "{}",
          rule.name
        );
      }
    }
  }

  #[test]
  fn without_settings_the_recommended_rules_run_at_their_own_severity() {
    let settings = LinterSettings::default();
    for rule in rules() {
      let enabled = settings.enabled(rule);
      assert_eq!(enabled.is_some(), rule.recommended, "{}", rule.name);
      if let Some(enabled) = enabled {
        assert_eq!(enabled.severity, rule.severity);
      }
    }
  }

  #[test]
  fn a_rule_wins_over_its_group_and_a_group_over_recommended() {
    let (settings, issues) = parse_linter(&object(
      r#"{"rules": {"recommended": false, "style": "error", "security": {"noSqlExec": "off", "noSystemCommand": "on"},
          "complexity": {"noLongSubprogram": {"level": "warn", "options": {"maxStatements": 10}}}}}"#,
    ));
    assert!(issues.is_empty(), "{issues:?}");
    let level = |group, name| settings.level(find_rule(group, name).unwrap());
    assert_eq!(level("style", "noCommentedCode"), Level::Error);
    assert_eq!(level("style", "useScriptNaming"), Level::Error);
    assert_eq!(level("security", "noSqlExec"), Level::Off);
    assert_eq!(level("security", "noSystemCommand"), Level::On);
    // `recommended: false` turns off the recommended rules nobody named.
    assert_eq!(level("security", "noSqlConcatenation"), Level::Off);
    let long = settings
      .enabled(find_rule("complexity", "noLongSubprogram").unwrap())
      .unwrap();
    assert_eq!(long.severity, Severity::Warning);
    assert_eq!(long.options, Some(serde_json::json!({"maxStatements": 10})));
  }

  #[test]
  fn a_group_can_turn_its_recommended_rules_off() {
    let (settings, issues) = parse_linter(&object(r#"{"rules": {"security": {"recommended": false}}}"#));
    assert!(issues.is_empty(), "{issues:?}");
    assert_eq!(settings.level(find_rule("security", "noSqlExec").unwrap()), Level::Off);
    assert_eq!(
      settings.level(find_rule("suspicious", "noEqualsNull").unwrap()),
      Level::On
    );
  }

  fn issue_paths(json: &str) -> Vec<(String, String, Vec<String>)> {
    parse_linter(&object(json))
      .1
      .into_iter()
      .map(|issue| (issue.path.join("."), issue.message, issue.known_keys))
      .collect()
  }

  #[test]
  fn unknown_keys_bad_levels_and_bad_option_keys_are_issues_with_their_path() {
    let issues = issue_paths(
      r#"{"rulez": {}, "rules": {"stlye": "off", "style": {"noCommentedCod": "off", "noCommentedCode": "loud"},
          "complexity": {"noLongSubprogram": {"level": "warn", "options": {"maxStatement": 10}}},
          "suspicious": {"noEqualsNull": {"options": {}}}}}"#,
    );
    assert_eq!(issues.len(), 6, "{issues:#?}");
    assert_eq!(issues[0].0, "linter");
    assert_eq!(issues[0].2, ["rules"]);
    assert_eq!(issues[1].0, "linter.rules");
    assert!(issues[1].1.contains("stlye"));
    assert!(issues[1].2.iter().any(|key| key == "style"));
    assert_eq!(issues[2].0, "linter.rules.style");
    assert!(issues[2].2.iter().any(|key| key == "noCommentedCode"));
    assert_eq!(issues[3].0, "linter.rules.style.noCommentedCode");
    assert_eq!(issues[4].0, "linter.rules.complexity.noLongSubprogram.options");
    assert!(issues[4].1.contains("maxStatement"), "{}", issues[4].1);
    assert_eq!(issues[4].2, ["maxStatements", "maxDepth"]);
    assert_eq!(issues[5].0, "linter.rules.suspicious.noEqualsNull.options");
    assert!(issues[5].1.contains("no options"));
    assert!(issues.iter().all(|issue| issue.1.ends_with('.')), "{issues:#?}");
  }

  /// A key one slip away from a known key gets that key as a hint; one far from all of them gets none.
  #[test]
  fn an_unknown_key_close_to_a_known_one_suggests_it() {
    let hints: Vec<_> = parse_linter(&object(
      r#"{"rules": {"styl": "on", "Style": {"noCommentedCod": "off"}, "whatever": "on",
          "complexity": {"noLongSubprogram": {"options": {"maxStatement": 10}}}}}"#,
    ))
    .1
    .iter()
    .map(|issue| issue.hint.clone())
    .collect();
    assert_eq!(
      hints,
      [
        Some("Did you mean `style`?".to_string()),
        Some("Did you mean `style`?".to_string()),
        None,
        Some("Did you mean `maxStatements`?".to_string()),
      ]
    );
  }

  /// A wrong part is skipped: the rest of the settings still apply.
  #[test]
  fn a_wrong_part_is_skipped_and_the_rest_applies() {
    let (settings, issues) = parse_linter(&object(
      r#"{"rules": {"style": {"noCommentedCode": "loud", "useScriptNaming": "on"},
          "complexity": {"noLongSubprogram": {"options": {"maxStatement": 10}}}}}"#,
    ));
    assert_eq!(issues.len(), 2);
    assert_eq!(
      settings.level(find_rule("style", "noCommentedCode").unwrap()),
      Level::On
    );
    assert_eq!(
      settings.level(find_rule("style", "useScriptNaming").unwrap()),
      Level::On
    );
    let long = settings
      .enabled(find_rule("complexity", "noLongSubprogram").unwrap())
      .unwrap();
    assert_eq!(long.options, None);
  }

  #[test]
  fn a_value_of_the_wrong_type_is_an_issue() {
    let issues = issue_paths(r#"{"rules": {"recommended": "yes", "style": 3}}"#);
    let paths: Vec<_> = issues.iter().map(|issue| issue.0.as_str()).collect();
    assert_eq!(paths, ["linter.rules.recommended", "linter.rules.style"]);
    assert_eq!(issue_paths(r#"[]"#)[0].0, "linter");
  }
}
