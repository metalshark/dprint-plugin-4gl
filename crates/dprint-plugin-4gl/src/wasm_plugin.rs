//! The plugin handler: dprint's plugin information, configuration resolution and `format`, and the Biome lint
//! extension (`lint`, `fix_all`, `debug_tree` and `get_config_issues`), whose exports come from
//! `biome_plugin_sdk`.
//!
//! The handler is stateless: each call parses from scratch, and nothing is kept between files.

use crate::configuration::{Configuration, resolve_config};
use crate::format_text::{FormatFailure, decode, format_text};
use crate::lint::{LintInput, debug_tree, fixes::fix_with_limit, lint_info, lint_with_limit};
use crate::linter::linter_issues;
use biome_plugin_sdk::types::{Analysis, ConfigIssue, LintInfo, LintInfoRequest, LintRequest};
use biome_plugin_sdk::{AnalysisInput, FixOutcome, LintHandler};
use dprint_core::configuration::{ConfigKeyMap, GlobalConfiguration};
use dprint_core::plugins::{
  CheckConfigUpdatesMessage, ConfigChange, FileMatchingInfo, FormatError, FormatResult, PluginInfo,
  PluginResolveConfigurationResult, SyncFormatRequest, SyncHostFormatRequest, SyncPluginHandler,
};

/// The key of the plugin's section in `dprint.json`.
const CONFIG_KEY: &str = "l4g";
/// The file extension the plugin formats.
const FILE_EXTENSION: &str = "src";

#[derive(Default)]
struct L4gPluginHandler;

impl SyncPluginHandler<Configuration> for L4gPluginHandler {
  fn resolve_config(
    &mut self,
    config: ConfigKeyMap,
    global_config: &GlobalConfiguration,
  ) -> PluginResolveConfigurationResult<Configuration> {
    let config = resolve_config(config, global_config);
    PluginResolveConfigurationResult {
      config: config.config,
      diagnostics: config.diagnostics,
      file_matching: FileMatchingInfo {
        file_extensions: vec![FILE_EXTENSION.to_string()],
        file_names: vec![],
        additive: false,
      },
    }
  }

  fn check_config_updates(&self, _message: CheckConfigUpdatesMessage) -> Result<Vec<ConfigChange>, FormatError> {
    Ok(Vec::new())
  }

  fn plugin_info(&mut self) -> PluginInfo {
    let version = env!("CARGO_PKG_VERSION").to_string();
    PluginInfo {
      name: env!("CARGO_PKG_NAME").to_string(),
      config_schema_url: format!("https://plugins.dprint.dev/metalshark/dprint-plugin-4gl/{version}/schema.json"),
      version,
      config_key: CONFIG_KEY.to_string(),
      help_url: env!("CARGO_PKG_REPOSITORY").to_string(),
      update_url: Some("https://plugins.dprint.dev/metalshark/dprint-plugin-4gl/latest.json".to_string()),
      supports_range_formatting: false,
      skip_stable_format: false,
    }
  }

  /// The licence text dprint shows: the repository licences and the third-party notices.
  fn license_text(&mut self) -> String {
    concat!(
      "dprint-plugin-4gl is licensed under either of the following, at your option.\n\n",
      "# MIT licence\n\n",
      include_str!("../LICENSE-MIT"),
      "\n\n# Apache licence, version 2.0\n\n",
      include_str!("../LICENSE-APACHE"),
      "\n\n",
      include_str!("../THIRD_PARTY_NOTICES.md"),
    )
    .to_string()
  }

  /// Formats the whole file. A request for a range is answered with no change: the plugin does not format ranges
  /// (`supports_range_formatting` is false), and the schema-4 `format_range` export reaches here with a range set.
  fn format(
    &mut self,
    request: SyncFormatRequest<Configuration>,
    _format_with_host: impl FnMut(SyncHostFormatRequest) -> FormatResult,
  ) -> FormatResult {
    if request.range.is_some() {
      return Ok(None);
    }
    let error = |failure: FormatFailure| FormatError::new(failure.to_string());
    if request.token.is_cancelled() {
      return Err(error(FormatFailure::Cancelled));
    }
    let text = decode(request.file_bytes).map_err(error)?;
    Ok(
      format_text(&text, request.config, &|| request.token.is_cancelled())
        .map_err(error)?
        .map(String::into_bytes),
    )
  }
}

/// Runs `action` on the file of an analysis call, with the lint settings of its configuration and the host's
/// cancellation token.
fn with_input<R>(input: &AnalysisInput<'_, Configuration>, action: impl FnOnce(&LintInput<'_>) -> R) -> R {
  let path = input.path.to_string_lossy();
  let token = input.token;
  action(&LintInput {
    text: input.text,
    path: &path,
    settings: &input.config.linter,
    is_cancelled: &|| token.is_cancelled(),
  })
}

fn diagnostic_limit(request: &LintRequest) -> usize {
  request.max_diagnostics.map_or(usize::MAX, |n| n as usize)
}

impl LintHandler<Configuration> for L4gPluginHandler {
  fn lint_info(&mut self, _request: &LintInfoRequest) -> LintInfo {
    lint_info()
  }

  fn lint(&mut self, request: &LintRequest, input: AnalysisInput<'_, Configuration>) -> Result<Analysis, String> {
    with_input(&input, |input| {
      lint_with_limit(request, input, diagnostic_limit(request))
    })
  }

  fn fix_all(&mut self, request: &LintRequest, input: AnalysisInput<'_, Configuration>) -> Result<FixOutcome, String> {
    let (text, analysis) = with_input(&input, |input| {
      fix_with_limit(request, input, diagnostic_limit(request))
    })?;
    Ok(FixOutcome { text, analysis })
  }

  fn debug_tree(&mut self, input: AnalysisInput<'_, Configuration>) -> Result<String, String> {
    with_input(&input, debug_tree)
  }

  /// The problems in the `linter` key. The formatter keys are checked by `resolve_config`, whose diagnostics dprint
  /// and Biome already show.
  fn config_issues(
    &mut self,
    raw: &ConfigKeyMap,
    _global: &GlobalConfiguration,
    _config: &Configuration,
  ) -> Vec<ConfigIssue> {
    linter_issues(raw)
  }
}

biome_plugin_sdk::generate_plugin_code!(L4gPluginHandler, L4gPluginHandler, Configuration; fix_all, debug_tree, config_issues);

#[cfg(test)]
mod tests {
  use super::L4gPluginHandler;
  use crate::configuration::Configuration;
  use crate::format_text::MAX_FILE_BYTES;
  use dprint_core::plugins::{FormatRange, NullCancellationToken, SyncFormatRequest, SyncPluginHandler};
  use std::path::Path;

  fn request<'a>(bytes: &[u8], range: FormatRange, config: &'a Configuration) -> SyncFormatRequest<'a, Configuration> {
    SyncFormatRequest {
      file_path: Path::new("file.src"),
      file_bytes: bytes.to_vec(),
      config_id: dprint_core::plugins::FormatConfigId::from_raw(1),
      config,
      range,
      token: &NullCancellationToken,
    }
  }

  fn format(bytes: &[u8], range: FormatRange) -> Result<Option<Vec<u8>>, String> {
    let config = Configuration::default();
    L4gPluginHandler
      .format(request(bytes, range, &config), |_| {
        unreachable!("the plugin never formats through the host")
      })
      .map_err(|error| error.to_string())
  }

  #[test]
  fn a_whole_file_request_formats() {
    assert_eq!(format(b"a=1\n", None), Ok(Some(b"a = 1\n".to_vec())));
  }

  /// The plugin does not format ranges, so a ranged request (the `format_range` export) changes nothing.
  #[test]
  fn a_range_request_is_no_change() {
    assert_eq!(format(b"a=1\nb=2\n", Some(0..3)), Ok(None));
  }

  #[test]
  fn an_oversized_or_non_utf8_file_is_an_error_not_a_trap() {
    let error = format(&vec![b'a'; MAX_FILE_BYTES + 1], None).unwrap_err();
    assert!(error.contains("4 MiB"), "{error}");
    let error = format(b"A = '\xff'\n", None).unwrap_err();
    assert!(error.contains("not valid UTF-8"), "{error}");
  }

  #[test]
  fn plugin_info_names_the_plugin_and_its_registry_urls() {
    let info = L4gPluginHandler.plugin_info();
    assert_eq!(info.config_key, "l4g");
    assert_eq!(info.name, "dprint-plugin-4gl");
    assert_eq!(
      info.config_schema_url,
      format!(
        "https://plugins.dprint.dev/metalshark/dprint-plugin-4gl/{}/schema.json",
        info.version
      )
    );
    assert_eq!(
      info.update_url.as_deref(),
      Some("https://plugins.dprint.dev/metalshark/dprint-plugin-4gl/latest.json")
    );
  }

  /// The schema names its own release URL with the placeholder version, which the release replaces with the tag.
  #[test]
  fn the_schema_id_is_the_release_url_with_the_placeholder_version() {
    let info = L4gPluginHandler.plugin_info();
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../../schema.json")).expect("JSON");
    assert_eq!(
      schema["$id"],
      info.config_schema_url.replace(&info.version, "0.0.0").as_str()
    );
    assert!(
      !info.version.starts_with('v') && !info.version.contains('-'),
      "{}",
      info.version
    );
  }

  #[test]
  fn licence_text_holds_the_licences_and_the_notices() {
    let text = L4gPluginHandler.license_text();
    assert!(text.contains("Permission is hereby granted"), "MIT text");
    assert!(text.contains("Apache License"), "Apache text");
    assert!(text.contains("Third-party notices"), "THIRD_PARTY_NOTICES");
    assert!(text.contains("dprint-core"), "the dprint-core notice");
  }
}

/// The lint extension through the handler, as the SDK's exports call it.
#[cfg(test)]
mod lint_tests {
  use super::L4gPluginHandler;
  use crate::configuration::{Configuration, resolve_config};
  use crate::format_text::MAX_FILE_BYTES;
  use biome_plugin_sdk::types::{
    Analysis, AnalysisCategory, ByteRange, FixKind, FixMode, LintInfoRequest, LintRequest, RuleKind, Severity,
  };
  use biome_plugin_sdk::{AnalysisInput, LINT_VERSION, LintHandler};
  use dprint_core::configuration::{ConfigKeyMap, GlobalConfiguration};
  use dprint_core::plugins::{CancellationToken, NullCancellationToken};
  use std::path::Path;

  /// `= null` in SQL text: one `noEqualsNull` diagnostic (recommended).
  const EQUALS_NULL: &str = "Subprog SAMPLE\nLocal Char QUERY(300)\nQUERY = \"select a from ORDERS where b = null\"\nExecsql From \"5\" Sql QUERY\nEnd\n";
  /// Five statements in one subprogram: a `noLongSubprogram` diagnostic (not recommended) at `maxStatements: 4`.
  const LONG: &str = "Subprog ONE(INPUTA)\nValue Char INPUTA\nLocal Char TEXTA(10)\nTEXTA = \"a\"\nTEXTA = \"b\"\nTEXTA = \"c\"\nTEXTA = INPUTA\nEnd\n";
  /// A parse error: `If` without `Endif`.
  const BROKEN: &str = "If 1\nA = 1\n";

  fn config(json: &str) -> Configuration {
    let map: ConfigKeyMap = serde_json::from_str(json).expect("JSON");
    let resolved = resolve_config(map, &GlobalConfiguration::default());
    assert!(resolved.diagnostics.is_empty(), "{:?}", resolved.diagnostics);
    resolved.config
  }

  fn input<'a>(
    text: &'a str,
    config: &'a Configuration,
    token: &'a dyn CancellationToken,
  ) -> AnalysisInput<'a, Configuration> {
    AnalysisInput {
      path: Path::new("SAMPLE.src"),
      text,
      config,
      token,
    }
  }

  fn lint_with(text: &str, config: &Configuration, request: &LintRequest) -> Result<Analysis, String> {
    L4gPluginHandler.lint(request, input(text, config, &NullCancellationToken))
  }

  fn lint(text: &str, request: &LintRequest) -> Analysis {
    lint_with(text, &Configuration::default(), request).expect("lint")
  }

  fn request() -> LintRequest {
    LintRequest::new(LINT_VERSION)
  }

  fn categories(analysis: &Analysis) -> Vec<&str> {
    analysis
      .diagnostics
      .iter()
      .map(|diagnostic| diagnostic.category.as_deref().unwrap_or("-"))
      .collect()
  }

  fn slice(text: &str, range: ByteRange) -> &str {
    &text[range.start() as usize..range.end() as usize]
  }

  #[test]
  fn lint_info_describes_the_language_and_every_rule() {
    let info = L4gPluginHandler.lint_info(&LintInfoRequest::new(LINT_VERSION));
    assert_eq!(info.language_id, "l4g");
    assert_eq!(info.display_name, "Sage X3 4GL");
    assert_eq!(info.rules.len(), crate::linter::rules().len());
    assert_eq!(info.memory_per_input_byte, crate::lint::MEMORY_PER_INPUT_BYTE);
    assert_eq!(
      info.format_memory_per_input_byte,
      Some(crate::lint::FORMAT_MEMORY_PER_INPUT_BYTE)
    );
    assert_eq!(info.shadow_stack_bytes, Some(1024 * 1024));
    assert_eq!(info.global_keys, [biome_plugin_sdk::types::GlobalKey::FormatWithErrors]);
    assert_eq!(
      info.report_url.as_deref(),
      Some("https://github.com/metalshark/dprint-plugin-4gl/issues")
    );
    let rule = info
      .rules
      .iter()
      .find(|rule| rule.name == "noUnusedLocals")
      .expect("noUnusedLocals");
    assert_eq!(rule.kind, RuleKind::Lint);
    assert_eq!(rule.group, "style");
    assert_eq!(rule.severity, Severity::Information);
    assert!(rule.recommended);
    assert_eq!(rule.fix, FixKind::None);
    assert_eq!(rule.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(rule.summary, "Disallow a local or a label that nothing uses.");
    assert_eq!(
      rule.docs_link.as_deref(),
      Some(
        "https://github.com/metalshark/dprint-plugin-4gl/blob/main/crates/biome_l4g_analyze/README.md#nounusedlocals"
      )
    );
    let recommended = info.rules.iter().filter(|rule| rule.recommended).count();
    assert!((30..info.rules.len()).contains(&recommended), "{recommended}");
    // The JSON the host reads is camelCase.
    let json = serde_json::to_value(&info).unwrap();
    assert_eq!(json["languageId"], "l4g");
    assert_eq!(
      json["rules"][0]["docsLink"]
        .as_str()
        .map(|link| link.contains("README.md#")),
      Some(true)
    );
  }

  #[test]
  fn lint_reports_rule_diagnostics_with_category_range_and_link() {
    let analysis = lint(EQUALS_NULL, &request());
    assert!(!analysis.has_errors);
    assert_eq!(categories(&analysis), ["lint/suspicious/noEqualsNull"]);
    let diagnostic = &analysis.diagnostics[0];
    let range = diagnostic.range.expect("a range");
    assert_eq!(slice(EQUALS_NULL, range), "Execsql From \"5\" Sql QUERY");
    assert!(diagnostic.link.as_deref().unwrap().ends_with("README.md#noequalsnull"));
    assert!(!diagnostic.message.is_empty());
    assert!(diagnostic.message.iter().all(|span| !span.text.contains('\n')));
    assert!(diagnostic.actions.is_empty(), "actions only when asked for");
  }

  /// The analyzer's diagnostics about suppression comments keep their own categories, never none.
  #[test]
  fn suppression_comment_diagnostics_keep_their_categories() {
    let unused = format!("# biome-ignore lint/suspicious/noEqualsNull: not on this line\n{EQUALS_NULL}");
    let analysis = lint(&unused, &request());
    let mut found = categories(&analysis);
    found.sort_unstable();
    assert_eq!(found, ["lint/suspicious/noEqualsNull", "suppressions/unused"]);
    let malformed = format!("# biome-ignore\n{EQUALS_NULL}");
    let analysis = lint(&malformed, &request());
    let found = categories(&analysis);
    assert!(
      found.contains(&"suppressions/parse") && !found.contains(&"-"),
      "{found:?}"
    );
  }

  /// The analyzer skips a script the platform generates, which it tells by the file name; the path is passed to it.
  #[test]
  fn a_generated_script_has_no_rule_diagnostics_but_keeps_its_parse_errors() {
    let config = Configuration::default();
    let generated = |text| {
      let input = AnalysisInput {
        path: Path::new("src/WSAMPLE.src"),
        text,
        config: &config,
        token: &NullCancellationToken,
      };
      L4gPluginHandler.lint(&request(), input).expect("lint")
    };
    assert!(!lint(EQUALS_NULL, &request()).diagnostics.is_empty());
    assert!(generated(EQUALS_NULL).diagnostics.is_empty());
    let broken = generated(BROKEN);
    assert!(broken.has_errors);
    assert!(!broken.diagnostics.is_empty());
    assert!(categories(&broken).iter().all(|category| *category == "parse"));
  }

  #[test]
  fn only_a_banner_comment_marks_a_generated_wrapper() {
    let req = request().with_only(vec!["style/noUnusedLocals".into()]);
    let banner = "Publication d'un web-service";
    for (line, generated) in [
      (format!("# {banner}"), true),
      (format!("Infbox \"{banner}\""), false),
      (format!("# biome-ignore lint/style/noUnusedLocals: {banner}"), false),
      (format!("# {}{banner}", "é".repeat(390)), false),
    ] {
      let text = format!("Subprog SAMPLE\nLocal Integer UNUSED\n{line}\nEnd\n");
      let result = lint(&text, &req);
      assert_eq!(
        categories(&result).contains(&"lint/style/noUnusedLocals"),
        !generated,
        "{line}"
      );
    }
  }

  #[test]
  fn sql_dialects_follow_each_from_selector() {
    let req = request().with_only(vec!["performance/noFunctionOnColumn".into()]);
    let mut text = String::from("Subprog SAMPLE(DB)\nValue Char DB\n");
    for selector in ["\"3\"", "\"o\"", "\"O\"", "\"5\"", "\"s\"", "\"S\"", "DB"] {
      text.push_str(&format!(
        "For (Char A) From {selector} Sql \"select a from t where trunc(created_at)=trunc(sysdate)\" As [RES]\nNext\n"
      ));
    }
    text.push_str("End\n");
    let analysis = lint(&text, &req);
    assert!(!analysis.has_errors);
    assert_eq!(categories(&analysis), ["lint/performance/noFunctionOnColumn"; 4]);
    for (d, expected) in analysis.diagnostics.iter().zip(["\"3\"", "\"o\"", "\"O\"", "DB"]) {
      assert!(slice(&text, d.range.unwrap()).contains(expected));
    }
  }

  #[test]
  fn sql_dialect_regressions() {
    for (db, query, rule, count) in [
      (
        "3",
        "select a from t order by a fetch first 10 rows only",
        "performance/noOpenEndedRead",
        0,
      ),
      (
        "O",
        "select a from t order by a fetch first 10 rows only",
        "performance/useSqlRowLimit",
        0,
      ),
      (
        "O",
        "select a from t where rownum <= 10 order by a",
        "performance/useSqlRowLimit",
        0,
      ),
      (
        "O",
        "select a from t where a=q'[it's a select *]'",
        "suspicious/noUnassembledSql",
        0,
      ),
      (
        "O",
        "select a from t where a=q'[it's a select *]'",
        "performance/noSqlSelectStar",
        0,
      ),
      (
        "O",
        "select a from t where trunc(:p)=a",
        "performance/noFunctionOnColumn",
        0,
      ),
      (
        "5",
        "select a from t order by a offset 0 rows fetch next 10 rows only",
        "performance/noOpenEndedRead",
        0,
      ),
      (
        "5",
        "select a from t where b=1 order by a offset 0 rows",
        "performance/useSqlRowLimit",
        1,
      ),
      (
        "S",
        "select top (@n) * from t order by a",
        "performance/noSqlSelectStar",
        1,
      ),
      (
        "S",
        "select top (@n) * from t order by a",
        "performance/useSqlRowLimit",
        0,
      ),
      (
        "5",
        "select a from t where a like N'%x'",
        "performance/noLeadingLikeWildcard",
        1,
      ),
      (
        "O",
        "select a from t where a like q'[_x]'",
        "performance/noLeadingLikeWildcard",
        1,
      ),
      (
        "O",
        "select a from t where a like '_x'",
        "performance/noLeadingLikeWildcard",
        1,
      ),
      (
        "5",
        "with src as (select a from u where b=1) update ORDERS set a=(select max(a) from src)",
        "correctness/useWhereOnUpdateDelete",
        1,
      ),
      (
        "5",
        "update #tmp set a=1; update @tmp set b=2",
        "security/noDirectX3Write",
        0,
      ),
      ("5", "select NOLOCK_FLAG from t", "nursery/noSqlServerOnlySyntax", 0),
      ("5", "select a from [Order Lines]", "nursery/noSqlServerOnlySyntax", 1),
      ("O", "select nvl(a,0) from t", "nursery/noOracleOnlySyntax", 1),
    ] {
      let text = format!("Subprog SAMPLE\nExecsql From \"{db}\" Sql \"{query}\"\nEnd\n");
      let result = lint(&text, &request().with_only(vec![rule.into()]));
      assert!(!result.has_errors, "{query}");
      assert_eq!(result.diagnostics.len(), count, "{query} {rule}");
    }
  }

  #[test]
  fn direct_writes_after_custom_tables_and_reads() {
    let req = request().with_only(vec!["security/noDirectX3Write".into()]);
    let text = "Subprog SAMPLE\nLocal Char QUERY(300)\nQUERY = \"select ';'; update ZONE set a=1; update ORDERS set b=2; delete from ITEMS where id=1\"\nExecsql From \"5\" Sql QUERY\nEnd\n";
    let analysis = lint(text, &req);
    assert_eq!(categories(&analysis), ["lint/security/noDirectX3Write"; 2]);
  }

  #[test]
  fn whole_file_syntax_limits_preserve_error_state() {
    let text = "Subprog A(\n".repeat(10);
    let syntax = request().with_categories(vec![AnalysisCategory::Syntax]);
    let all = lint(&text, &syntax);
    assert!(all.diagnostics.len() > 1);
    for n in [0, 1] {
      let limited = lint(&text, &syntax.clone().with_max_diagnostics(n));
      assert!(limited.has_errors);
      assert_eq!(limited.diagnostics, all.diagnostics[..n as usize]);
    }
    let ranged = syntax
      .with_max_diagnostics(0)
      .with_ranges(vec![ByteRange::new(0, text.len() as u32).unwrap()]);
    let limited = lint(&text, &ranged);
    assert!(limited.has_errors);
    assert!(limited.diagnostics.is_empty());
    assert_eq!(native_lint(&text, &ranged), all);
  }

  #[test]
  fn the_syntax_category_alone_gives_the_parse_errors_only() {
    let syntax = request().with_categories(vec![AnalysisCategory::Syntax]);
    let analysis = lint(BROKEN, &syntax);
    assert!(analysis.has_errors);
    assert!(!analysis.diagnostics.is_empty());
    assert!(categories(&analysis).iter().all(|category| *category == "parse"));
    assert!(analysis.diagnostics.iter().all(|d| d.severity == Severity::Error));
    // The SDK routes a syntax-only request to `syntax_diagnostics`, which gives the same.
    let routed = L4gPluginHandler
      .syntax_diagnostics(input(BROKEN, &Configuration::default(), &NullCancellationToken))
      .unwrap();
    assert_eq!(routed, analysis);
    // And no rule runs.
    assert!(lint(EQUALS_NULL, &syntax).diagnostics.is_empty());
  }

  #[test]
  fn the_lint_category_alone_leaves_the_parse_errors_out_but_still_says_the_file_has_errors() {
    let analysis = lint(BROKEN, &request().with_categories(vec![AnalysisCategory::Lint]));
    assert!(analysis.has_errors);
    assert!(!categories(&analysis).contains(&"parse"));
    let analysis = lint(BROKEN, &request());
    assert!(categories(&analysis).contains(&"parse"));
    // The plugin has no assist actions.
    let assist = lint(EQUALS_NULL, &request().with_categories(vec![AnalysisCategory::Assist]));
    assert_eq!(assist, Analysis::new());
  }

  #[test]
  fn only_runs_the_rules_it_names_whatever_their_level_and_skip_leaves_them_out() {
    // `noLongSubprogram` is not recommended, so it does not run by default.
    let options = config(
      r#"{"linter": {"rules": {"complexity": {"noLongSubprogram": {"level": "off", "options": {"maxStatements": 4}}}}}}"#,
    );
    assert!(lint_with(LONG, &options, &request()).unwrap().diagnostics.is_empty());
    let only = request().with_only(vec!["complexity/noLongSubprogram".to_string()]);
    let analysis = lint_with(LONG, &options, &only).unwrap();
    assert_eq!(categories(&analysis), ["lint/complexity/noLongSubprogram"]);
    // A group selects all of its rules.
    let group = request().with_only(vec!["suspicious".to_string()]);
    assert_eq!(categories(&lint(EQUALS_NULL, &group)), ["lint/suspicious/noEqualsNull"]);
    for skip in ["suspicious", "suspicious/noEqualsNull"] {
      let skipped = request().with_skip(vec![skip.to_string()]);
      assert!(lint(EQUALS_NULL, &skipped).diagnostics.is_empty(), "{skip}");
    }
    let unknown = request().with_only(vec!["suspicious/noSuchRule".to_string()]);
    let error = lint_with(EQUALS_NULL, &Configuration::default(), &unknown).unwrap_err();
    assert!(error.contains("suspicious/noSuchRule"), "{error}");
  }

  #[test]
  fn resolved_rule_options_are_local_to_the_config_and_survive_selection() {
    let json =
      r#"{"linter":{"rules":{"complexity":{"noLongSubprogram":{"level":"off","options":{"maxStatements":4}}}}}}"#;
    let custom = config(json);
    assert_eq!(custom, config(json));
    let only = request().with_only(vec!["complexity/noLongSubprogram".into()]);
    let expected = lint_with(LONG, &custom, &only).unwrap();
    assert_eq!(categories(&expected), ["lint/complexity/noLongSubprogram"]);
    assert!(lint(LONG, &only).diagnostics.is_empty());
    assert!(lint_with(LONG, &custom, &request()).unwrap().diagnostics.is_empty());
    assert_eq!(lint_with(LONG, &custom.clone(), &only).unwrap(), expected);
    // An invalid level discards the entire rule setting, including otherwise valid options.
    let invalid = config(&json.replace("off", "invalid"));
    assert!(lint_with(LONG, &invalid, &only).unwrap().diagnostics.is_empty());
  }

  #[test]
  fn rule_levels_and_options_come_from_the_linter_key() {
    let options = config(
      r#"{"linter": {"rules": {"complexity": {"noLongSubprogram": {"level": "error", "options": {"maxStatements": 4}}}}}}"#,
    );
    let analysis = lint_with(LONG, &options, &request()).unwrap();
    let long: Vec<_> = analysis
      .diagnostics
      .iter()
      .filter(|d| d.category.as_deref() == Some("lint/complexity/noLongSubprogram"))
      .collect();
    assert_eq!(long.len(), 1);
    assert_eq!(long[0].severity, Severity::Error);
    // The default `maxStatements` is 150.
    let on = config(r#"{"linter": {"rules": {"complexity": {"noLongSubprogram": "on"}}}}"#);
    let analysis = lint_with(LONG, &on, &request()).unwrap();
    assert!(!categories(&analysis).contains(&"lint/complexity/noLongSubprogram"));
    // A level overrides the rule's severity, and `off` turns it off.
    let warn = config(r#"{"linter": {"rules": {"suspicious": {"noEqualsNull": "info"}}}}"#);
    assert_eq!(
      lint_with(EQUALS_NULL, &warn, &request()).unwrap().diagnostics[0].severity,
      Severity::Information
    );
    let off = config(r#"{"linter": {"rules": {"suspicious": "off"}}}"#);
    assert!(lint_with(EQUALS_NULL, &off, &request()).unwrap().diagnostics.is_empty());
    let none = config(r#"{"linter": {"rules": {"recommended": false}}}"#);
    assert!(
      lint_with(EQUALS_NULL, &none, &request())
        .unwrap()
        .diagnostics
        .is_empty()
    );
  }

  #[test]
  fn ranges_keep_the_diagnostics_that_touch_them() {
    let start = EQUALS_NULL.find("Sql QUERY").unwrap() as u32;
    let inside = request().with_ranges(vec![ByteRange::new(start, start + 3).unwrap()]);
    assert_eq!(lint(EQUALS_NULL, &inside).diagnostics.len(), 1);
    let outside = request().with_ranges(vec![ByteRange::new(0, 5).unwrap()]);
    assert!(lint(EQUALS_NULL, &outside).diagnostics.is_empty());
  }

  #[test]
  fn an_excluded_diagnostic_leaves_the_action_budget_for_the_next_one() {
    let text = EQUALS_NULL.replace("End\n", "Execsql From \"5\" Sql QUERY\nEnd\n");
    let full = lint(&text, &request().with_actions(true));
    let second = &full.diagnostics[1];
    let end = second.range.unwrap().end();
    let ranged = request()
      .with_ranges(vec![ByteRange::new(end, end).unwrap()])
      .with_actions(true)
      .with_max_diagnostics(1);
    let result = lint(&text, &ranged);
    assert_eq!(result.diagnostics, full.diagnostics[1..]);
    assert!(!result.diagnostics[0].actions.is_empty());
    assert_eq!(fix(&text, &ranged).analysis, result);
  }

  #[test]
  fn spelling_suggestions_reach_late_candidates_in_declaration_order() {
    let req = request().with_only(vec!["suspicious/noMisspelledAssignment".into()]);
    for count in [63, 64, 65, 1024] {
      let mut text = String::new();
      for i in 0..count / 2 {
        text.push_str(&format!("Global Integer COU{i:04}\n"));
      }
      text.push_str("Subprog SAMPLE\n");
      for i in count / 2..count {
        text.push_str(&format!("Local Integer COU{i:04}\n"));
      }
      // Both match. COUNTRY comes first in declaration order, COUNTRA in lexical order.
      text.push_str("Local Integer COUNTRY\nLocal Integer COUNTRA\nCOUNTRX = 1\nEnd\n");
      let result = lint(&text, &req);
      assert_eq!(result.diagnostics.len(), 1, "after {count} unrelated names");
      assert!(result.diagnostics[0].message.iter().any(|s| s.text.contains("COUNTRY")));
    }
  }

  #[test]
  fn spelling_suggestions_are_local_to_the_unit_and_keep_shared_binding_order() {
    let text = "Global Integer COUNTZ
Subprog FIRST
Local Integer COUNTX
COUNTY = 1
COUNTY = 2
End
Subprog SECOND
Local Integer COUNT
COUNTY = 1
End
";
    let req = request().with_only(vec!["suspicious/noMisspelledAssignment".into()]);
    let result = lint(text, &req);
    let messages: Vec<String> = result
      .diagnostics
      .iter()
      .map(|d| d.message.iter().map(|span| span.text.as_str()).collect())
      .collect();
    assert_eq!(messages.len(), 3);
    // Same length: the earlier shared declaration wins. The shorter local wins in SECOND.
    assert!(messages[0].contains("COUNTZ"), "{messages:?}");
    assert_eq!(messages[0], messages[1]);
    assert!(messages[2].contains("COUNT?"), "{messages:?}");
  }

  #[test]
  fn cached_inline_actions_keep_indentation_and_custom_reasons() {
    let text = "Subprog SAMPLE\r\n  Local Integer FIRST\r\n# note\r\n\tLocal Integer SECOND\r\nEnd\r\n";
    let req = request()
      .with_only(vec!["style/noUnusedLocals".into()])
      .with_actions(true)
      .with_suppression_reason("vérifié");
    let result = lint(text, &req);
    assert_eq!(result.diagnostics.len(), 2);
    for diagnostic in result.diagnostics {
      assert_eq!(diagnostic.actions.len(), 2);
      assert!(diagnostic.actions[0].edits[0].replacement.contains("vérifié"));
    }
  }

  #[test]
  fn handlers_use_the_first_matching_label_in_their_own_unit() {
    let text = "Subprog FIRST\nOnerrgo $failed\nOnerrgo $FAILED\nReturn\n$FAILED\nReturn\n$FAILED\nInfbox 1\nReturn\nEnd\nSubprog SECOND\nOnerrgo $FAILED\nOnerrgo $MISSING\nReturn\n$FAILED\nInfbox 1\nReturn\nEnd\n";
    let req = request().with_only(vec!["suspicious/noSwallowedError".into()]);
    let result = lint(text, &req);
    assert_eq!(categories(&result), ["lint/suspicious/noSwallowedError"; 2]);
    let second = text.find("Subprog SECOND").unwrap();
    assert!(
      result
        .diagnostics
        .iter()
        .all(|d| (d.range.unwrap().start() as usize) < second)
    );
  }

  #[test]
  fn ranges_are_on_character_boundaries() {
    let text = "# é ü ñ\nIf 'éé' )\nSubprog SAMPLE\nLocal Char QUERY(300)\nQUERY = \"select 'é' from ORDERS where b = null\"\nExecsql From \"5\" Sql QUERY\nEnd\n";
    let analysis = lint(text, &request().with_actions(true));
    assert!(analysis.diagnostics.len() >= 2, "{:?}", categories(&analysis));
    let mut ranges = Vec::new();
    for diagnostic in analysis.diagnostics {
      ranges.extend(diagnostic.range);
      for action in diagnostic.actions {
        ranges.extend(action.edits.iter().map(|edit| edit.range));
      }
    }
    for range in ranges {
      assert!(
        text.is_char_boundary(range.start() as usize) && text.is_char_boundary(range.end() as usize),
        "{range:?}"
      );
    }
  }

  #[test]
  fn actions_are_suppressions_with_sorted_edits_that_suppress_the_diagnostic() {
    let analysis = lint(
      EQUALS_NULL,
      &request().with_actions(true).with_suppression_reason("checked by hand"),
    );
    let diagnostic = &analysis.diagnostics[0];
    let inline = diagnostic
      .actions
      .iter()
      .find(|action| action.category.kind == "quickFix.suppressRule.inline")
      .expect("an inline suppression");
    assert_eq!(inline.rule.as_deref(), Some("suspicious/noEqualsNull"));
    assert!(diagnostic.actions.iter().all(|action| {
      action
        .edits
        .windows(2)
        .all(|pair| pair[0].range.end() <= pair[1].range.start())
    }));
    let mut fixed = EQUALS_NULL.to_string();
    for edit in inline.edits.iter().rev() {
      fixed.replace_range(
        edit.range.start() as usize..edit.range.end() as usize,
        &edit.replacement,
      );
    }
    assert!(
      fixed.contains("# biome-ignore lint/suspicious/noEqualsNull: checked by hand\n"),
      "{fixed}"
    );
    assert!(lint(&fixed, &request()).diagnostics.is_empty(), "{fixed}");
  }

  fn native_lint(text: &str, request: &LintRequest) -> Analysis {
    let config = Configuration::default();
    crate::wasm_plugin::with_input(&input(text, &config, &NullCancellationToken), |input| {
      crate::lint::lint_text(request, input)
    })
    .unwrap()
  }

  /// The native API retains all findings. Host responses only need the prefix the SDK keeps.
  #[test]
  fn only_the_diagnostics_the_host_keeps_carry_actions() {
    let text = EQUALS_NULL.replace("End\n", "Execsql From \"5\" Sql QUERY\nEnd\n");
    let limited = request().with_actions(true).with_max_diagnostics(1);
    let analysis = native_lint(&text, &limited);
    assert_eq!(lint(&text, &limited).diagnostics, analysis.diagnostics[..1]);
    assert!(lint(&text, &limited.with_max_diagnostics(0)).diagnostics.is_empty());
    let diagnostics = &analysis.diagnostics;
    assert_eq!(categories(&analysis), ["lint/suspicious/noEqualsNull"; 2]);
    assert!(!diagnostics[0].actions.is_empty());
    assert!(diagnostics[1].actions.is_empty());
    let unlimited = lint(&text, &request().with_actions(true));
    let first = &unlimited.diagnostics[0].actions;
    let second = &unlimited.diagnostics[1].actions;
    assert_eq!(first.len(), 2);
    assert_eq!(second.len(), 2);
    assert_ne!(first[0].edits, second[0].edits);
    assert_eq!(first[1], second[1]);
  }

  fn fix_with(text: &str, config: &Configuration, request: &LintRequest) -> biome_plugin_sdk::FixOutcome {
    L4gPluginHandler
      .fix_all(request, input(text, config, &NullCancellationToken))
      .expect("fix_all")
  }

  fn fix(text: &str, request: &LintRequest) -> biome_plugin_sdk::FixOutcome {
    fix_with(text, &Configuration::default(), request)
  }

  /// No rule has a fix yet, so the safe and unsafe modes change nothing and report what remains.
  #[test]
  fn fix_all_with_fixes_changes_nothing_and_reports_the_diagnostics() {
    for mode in [FixMode::Safe, FixMode::SafeAndUnsafe] {
      let outcome = fix(EQUALS_NULL, &request().with_fix_mode(mode));
      assert_eq!(outcome.text, None);
      assert_eq!(categories(&outcome.analysis), ["lint/suspicious/noEqualsNull"]);
    }
  }

  #[test]
  fn fix_limits_cap_reporting_without_losing_edits_or_parse_errors() {
    let text = "Subprog SAMPLE\nLocal Integer FIRST\nLocal Integer SECOND\nEnd\n";
    let req = request()
      .with_only(vec!["style/noUnusedLocals".into()])
      .with_actions(true);
    for mode in [FixMode::Safe, FixMode::SafeAndUnsafe] {
      let all = req.clone().with_fix_mode(mode);
      let expected = fix(text, &all);
      assert_eq!(expected.analysis.diagnostics.len(), 2);
      for n in [0, 1] {
        let limited = fix(text, &all.clone().with_max_diagnostics(n));
        assert_eq!(
          limited.analysis.diagnostics,
          expected.analysis.diagnostics[..n as usize]
        );
      }
    }
    let suppress = req
      .with_fix_mode(FixMode::Suppressions)
      .with_suppression_reason("reviewed")
      .with_max_diagnostics(0);
    let fixed = fix(text, &suppress).text.unwrap();
    assert_eq!(fixed.matches("# biome-ignore").count(), 2);
    let broken = fix(BROKEN, &request().with_max_diagnostics(0).with_fix_mode(FixMode::Safe));
    assert!(broken.analysis.has_errors);
    assert!(broken.analysis.diagnostics.is_empty());
  }

  #[test]
  fn consecutive_comments_settle_in_one_request() {
    let req = request()
      .with_only(vec!["style/noCommentedCode".into()])
      .with_suppression_reason("reviewed")
      .with_fix_mode(FixMode::Suppressions);
    for newline in ["\n", "\r\n"] {
      let line = format!("  # Call LOGGER(1){newline}");
      let text = format!("{}End{newline}", line.repeat(80));
      let expected = format!(
        "{}End{newline}",
        format!("  # biome-ignore lint/style/noCommentedCode: reviewed{newline}{line}").repeat(80)
      );
      for request in [
        &req,
        &req
          .clone()
          .with_ranges(vec![ByteRange::new(0, text.len() as u32).unwrap()]),
      ] {
        let result = fix(&text, request);
        assert!(result.analysis.diagnostics.is_empty());
        assert_eq!(result.text.as_deref(), Some(expected.as_str()));
        assert!(fix(&expected, request).text.is_none());
      }
    }
  }

  #[test]
  fn comment_actions_match_tree_edits_across_a_block() {
    let req = request()
      .with_only(vec!["style/noCommentedCode".into()])
      .with_suppression_reason("vérifié")
      .with_actions(true);
    for newline in ["\n", "\r\n"] {
      let text = format!(
        "\u{feff}# Call FIRST(1){newline}\t# Call SECOND(2){newline}  #WFOO = 3{newline}A = 1 # Call LAST(4){newline}End{newline}"
      );
      let result = lint(&text, &req);
      assert_eq!(result.diagnostics.len(), 4);
      for diagnostic in result.diagnostics {
        let edit = &diagnostic.actions[0].edits[0];
        let mut edited = text.clone();
        edited.replace_range(
          edit.range.start() as usize..edit.range.end() as usize,
          &edit.replacement,
        );
        assert_eq!(lint(&edited, &req).diagnostics.len(), 3, "{edited}");
      }
    }
  }

  #[test]
  fn naming_skips_bom_and_stacked_suppressions() {
    let req = request()
      .with_only(vec!["style/useScriptNaming".into()])
      .with_suppression_reason("reviewed")
      .with_fix_mode(FixMode::Suppressions);
    for header in ["", "  # header\r\n"] {
      let text = format!("\u{feff}{header}Subprog SAMPLE\r\nEnd\r\n");
      let result = fix(&text, &req);
      let fixed = result.text.unwrap();
      assert!(fixed.starts_with('\u{feff}'));
      assert_eq!(fixed.matches("# biome-ignore").count(), 1);
      assert!(lint(&fixed, &req).diagnostics.is_empty());
    }
  }

  #[test]
  fn commented_assignments_need_no_second_operator() {
    let req = request().with_only(vec!["style/noCommentedCode".into()]);
    let text = "# WFOO = 1\n# WFOO=1\n# WHELLO = \"a\"\n# When A = B\n# WORD in prose = value\nEnd\n";
    assert_eq!(categories(&lint(text, &req)), ["lint/style/noCommentedCode"; 3]);
  }

  #[test]
  fn suppression_ranges_select_only_matching_findings() {
    let text = "Subprog SAMPLE\nLocal Integer FIRST\nLocal Integer SECOND\nLocal Integer THIRD\nEnd\n";
    let req = request()
      .with_only(vec!["style/noUnusedLocals".into()])
      .with_suppression_reason("reviewed")
      .with_fix_mode(FixMode::Suppressions);
    let outside = req.clone().with_ranges(vec![ByteRange::new(0, 2).unwrap()]);
    assert!(fix(text, &outside).text.is_none());
    let ranges = ["FIRST", "THIRD"].map(|name| {
      let start = text.find(name).unwrap() as u32;
      ByteRange::new(start, start).unwrap()
    });
    let result = fix(text, &req.clone().with_ranges(ranges.to_vec()));
    let fixed = result.text.unwrap();
    assert_eq!(fixed.matches("# biome-ignore").count(), 2);
    assert!(fixed.contains("FIRST\nLocal Integer SECOND\n"));
    assert!(result.analysis.diagnostics.is_empty());
    let left = lint(&fixed, &req);
    assert_eq!(left.diagnostics.len(), 1, "{fixed} {left:?}");
    assert_eq!(slice(&fixed, left.diagnostics[0].range.unwrap()), "SECOND");
  }

  #[test]
  fn ranges_follow_the_same_line_across_suppression_passes() {
    let text = "Local Integer FIRST\nLocal Integer SECOND\n";
    let req = request()
      .with_only(vec!["style/noUnusedLocals".into(), "style/useScriptNaming".into()])
      .with_suppression_reason("reviewed")
      .with_fix_mode(FixMode::Suppressions)
      .with_ranges(vec![ByteRange::new(0, 19).unwrap()]);
    let outcome = fix(text, &req);
    let fixed = outcome.text.unwrap();
    assert_eq!(fixed.matches("# biome-ignore").count(), 2);
    assert!(fixed.ends_with(text));
    assert!(outcome.analysis.diagnostics.is_empty());
  }

  #[test]
  fn suppressions_preserve_the_bom_and_header() {
    let req = request()
      .with_only(vec!["style/noUnusedLocals".into()])
      .with_actions(true)
      .with_suppression_reason("reviewed")
      .with_fix_mode(FixMode::Suppressions);
    for header in ["", "# header\n", "  # header\r\n"] {
      let text = format!("\u{feff}{header}Local Integer FIRST\nEnd\n");
      let result = lint(&text, &req);
      assert_eq!(result.diagnostics.len(), 1);
      assert_eq!(result.diagnostics[0].actions.len(), 2);
      for action in &result.diagnostics[0].actions {
        let mut edited = text.clone();
        for edit in action.edits.iter().rev() {
          edited.replace_range(
            edit.range.start() as usize..edit.range.end() as usize,
            &edit.replacement,
          );
        }
        assert!(edited.starts_with('\u{feff}'), "{edited:?}");
        assert!(lint(&edited, &req).diagnostics.is_empty(), "{edited:?}");
      }
      let fixed = fix(&text, &req).text.unwrap();
      assert!(fixed.starts_with(&format!("\u{feff}{header}")));
      assert!(lint(&fixed, &req).diagnostics.is_empty());
    }
  }

  #[test]
  fn multiline_reasons_stay_inside_one_comment() {
    for eol in ["\n", "\r\n"] {
      let text = format!("Subprog SAMPLE{eol}Local Integer FIRST{eol}End{eol}");
      for reason in ["reviewed\ncontinued", "reviewed\r\ncontinued", "reviewed\rcontinued"] {
        let req = request()
          .with_only(vec!["style/noUnusedLocals".into()])
          .with_actions(true)
          .with_suppression_reason(reason)
          .with_fix_mode(FixMode::Suppressions);
        let result = lint(&text, &req);
        assert_eq!(result.diagnostics[0].actions.len(), 2);
        for action in &result.diagnostics[0].actions {
          let added = &action.edits[0].replacement;
          assert!(added.contains("reviewed continued"), "{added:?}");
          assert!(added.ends_with(eol));
          assert!(!added.trim_end_matches(eol).contains(['\r', '\n']));
        }
        let fixed = fix(&text, &req).text.unwrap();
        assert!(fixed.contains(&format!("reviewed continued{eol}")));
        assert!(lint(&fixed, &req).diagnostics.is_empty());
      }
    }
  }

  #[test]
  fn repeated_findings_share_an_edit_only_on_the_same_line() {
    let text = "Subprog SAMPLE\nLocal Integer FIRST, SECOND, THIRD\nLocal Integer FOURTH, FIFTH\nEnd\n";
    let req = request()
      .with_only(vec!["style/noUnusedLocals".into()])
      .with_actions(true)
      .with_suppression_reason("reviewed")
      .with_fix_mode(FixMode::Suppressions);
    let result = lint(text, &req);
    let ds = &result.diagnostics;
    assert_eq!(ds.len(), 5);
    assert_eq!(ds[0].actions, ds[2].actions);
    assert_ne!(ds[2].actions, ds[3].actions);
    for ranges in [vec![], vec![ByteRange::new(0, text.len() as u32).unwrap()]] {
      let outcome = fix(text, &req.clone().with_ranges(ranges));
      assert_eq!(outcome.text.unwrap().matches("# biome-ignore").count(), 2);
      assert!(outcome.analysis.diagnostics.is_empty());
    }
  }

  #[test]
  fn suppression_line_endings_and_reasons() {
    let text = "Subprog SAMPLE\r\nLocal Integer FIRST\r\nLocal Integer SECOND\r\nEnd\r\n";
    let req = request()
      .with_only(vec!["style/noUnusedLocals".into()])
      .with_actions(true)
      .with_suppression_reason("verified")
      .with_fix_mode(FixMode::Suppressions);
    let analysis = lint(text, &req);
    assert_eq!(analysis.diagnostics.len(), 2);
    for diagnostic in analysis.diagnostics {
      assert_eq!(diagnostic.actions.len(), 2);
      for action in diagnostic.actions {
        let added = &action.edits[0].replacement;
        assert!(added.contains("verified"), "{added:?}");
        assert!(added.contains("\r\n"), "{added:?}");
      }
    }
    let fixed = fix(text, &req).text.unwrap();
    assert_eq!(fixed.matches("verified\r\n").count(), 2);
    assert!(!fixed.replace("\r\n", "").contains('\n'));
  }

  #[test]
  fn omitted_action_limit_is_unlimited() {
    use std::fmt::Write;
    let mut source = String::from("Subprog SAMPLE\n");
    for i in 0..1002 {
      writeln!(source, "Local Integer VAR{i}").unwrap();
    }
    source.push_str("End\n");
    let result = lint(
      &source,
      &request()
        .with_only(vec!["style/noUnusedLocals".into()])
        .with_actions(true),
    );
    assert_eq!(result.diagnostics.len(), 1002);
    assert!(result.diagnostics.iter().all(|d| d.actions.len() == 2));
  }

  #[test]
  fn fix_all_with_suppressions_suppresses_every_diagnostic() {
    // Diagnostics of two rules: `= null`, and a subprogram over `maxStatements`.
    let text = format!("{EQUALS_NULL}{LONG}");
    let config = config(
      r#"{"linter": {"rules": {"complexity": {"noLongSubprogram": {"level": "warn", "options": {"maxStatements": 4}}}}}}"#,
    );
    let suppress = request()
      .with_fix_mode(FixMode::Suppressions)
      .with_suppression_reason("legacy")
      .with_only(vec!["suspicious/noEqualsNull".to_string(), "complexity".to_string()]);
    let before = lint_with(&text, &config, &suppress).unwrap();
    assert!(before.diagnostics.len() >= 2, "{:?}", categories(&before));
    let outcome = fix_with(&text, &config, &suppress);
    let fixed = outcome.text.expect("suppression comments");
    assert!(
      fixed.contains("# biome-ignore lint/suspicious/noEqualsNull: legacy\n"),
      "{fixed}"
    );
    assert!(
      fixed.contains("# biome-ignore lint/complexity/noLongSubprogram: legacy\n"),
      "{fixed}"
    );
    assert!(
      outcome.analysis.diagnostics.is_empty(),
      "{:?}\n{fixed}",
      outcome.analysis
    );
    assert!(!biome_l4g_parser::parse_l4g(&fixed).has_errors(), "{fixed}");
    // Fixing the fixed text again changes nothing.
    assert_eq!(fix_with(&fixed, &config, &suppress).text, None);
  }

  /// Each diagnostic gets one suppression comment, however many passes `fix_all` may make: the script's name and the
  /// subprogram's both break `useScriptNaming`, and their comments go on the same token.
  #[test]
  fn fix_all_adds_one_suppression_comment_per_diagnostic() {
    let suppress = request()
      .with_fix_mode(FixMode::Suppressions)
      .with_suppression_reason("legacy")
      .with_only(vec!["style/useScriptNaming".to_string()]);
    let before = lint(EQUALS_NULL, &suppress);
    assert_eq!(categories(&before), ["lint/style/useScriptNaming"; 2]);
    let outcome = fix(EQUALS_NULL, &suppress);
    let fixed = outcome.text.expect("suppression comments");
    assert_eq!(fixed.matches("biome-ignore").count(), 1, "{fixed}");
    assert!(outcome.analysis.diagnostics.is_empty(), "{:?}", outcome.analysis);
  }

  /// The comment goes after the first line's indentation, and the whole-file diagnostic starts there too, so the
  /// comment covers it. A file with no code has nothing below a comment for it to cover: the pass that added one is
  /// undone, and the file is left as it was.
  #[test]
  fn fix_all_suppresses_a_whole_file_diagnostic_on_an_indented_first_line() {
    let config = config(r#"{"linter": {"rules": {"style": {"useScriptNaming": "on"}}}}"#);
    let suppress = request()
      .with_fix_mode(FixMode::Suppressions)
      .with_suppression_reason("legacy")
      .with_only(vec!["style/useScriptNaming".to_string()]);
    let text = "  Local Integer COUNT\n";
    assert_eq!(categories(&lint_with(text, &config, &suppress).unwrap()).len(), 2);
    let outcome = fix_with(text, &config, &suppress);
    let fixed = outcome.text.expect("a suppression comment");
    assert_eq!(
      fixed,
      "  # biome-ignore lint/style/useScriptNaming: legacy\n  Local Integer COUNT\n"
    );
    assert!(outcome.analysis.diagnostics.is_empty(), "{:?}", outcome.analysis);
    let blank = fix_with(" ", &config, &suppress);
    assert_eq!(blank.text, None);
    assert_eq!(categories(&blank.analysis), ["lint/style/useScriptNaming"; 2]);
  }

  /// Every rule fixture, with every group on: one `fix_all` with suppressions silences every rule diagnostic, leaves
  /// no comment that silences nothing, and a second changes nothing.
  #[test]
  fn fix_all_with_suppressions_settles_in_one_run_on_every_fixture() {
    let groups = [
      "complexity",
      "correctness",
      "nursery",
      "performance",
      "security",
      "style",
      "suspicious",
    ];
    let rules: Vec<_> = groups.iter().map(|group| format!("\"{group}\": \"on\"")).collect();
    let config = config(&format!(r#"{{"linter": {{"rules": {{{}}}}}}}"#, rules.join(", ")));
    let suppress = request()
      .with_fix_mode(FixMode::Suppressions)
      .with_suppression_reason("checked");
    let fix_at = |path: &Path, text: &str| {
      let input = AnalysisInput {
        path,
        text,
        config: &config,
        token: &NullCancellationToken,
      };
      L4gPluginHandler.fix_all(&suppress, input).expect("fix_all")
    };
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../biome_l4g_analyze/tests/specs");
    let mut files = Vec::new();
    let mut folders = vec![specs];
    while let Some(folder) = folders.pop() {
      for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
          folders.push(path);
        } else if path.extension().is_some_and(|extension| extension == "src") {
          files.push(path);
        }
      }
    }
    assert!(files.len() > 100, "{}", files.len());
    let mut fixed_files = 0;
    for path in files {
      let text = std::fs::read_to_string(&path).unwrap();
      let path = Path::new(path.file_name().unwrap());
      // Exercise the action equivalence check on all rules before suppressing them.
      lint_with(&text, &config, &suppress.clone().with_actions(true)).unwrap();
      let outcome = fix_at(path, &text);
      let left: Vec<_> = outcome
        .analysis
        .diagnostics
        .iter()
        .filter(|diagnostic| {
          diagnostic
            .category
            .as_deref()
            .is_none_or(|category| category.starts_with("lint/"))
        })
        .map(|diagnostic| {
          (
            diagnostic.category.clone(),
            diagnostic.range,
            diagnostic.message.clone(),
          )
        })
        .collect();
      let fixed = outcome.text.unwrap_or(text);
      assert!(left.is_empty(), "{}: {left:?}\n{fixed}", path.display());
      assert_eq!(
        fix_at(path, &fixed).text,
        None,
        "{}: a second run changed\n{fixed}",
        path.display()
      );
      fixed_files += 1;
    }
    assert!(fixed_files > 100);
  }

  #[test]
  fn config_issues_name_the_wrong_linter_keys() {
    let raw: ConfigKeyMap = serde_json::from_str(
      r#"{"keywordCase": "upper", "linter": {"rules": {"style": {"noCommentedCod": "off"},
          "complexity": {"noLongSubprogram": {"options": {"maxStatement": 4}}}}}}"#,
    )
    .unwrap();
    let resolved = resolve_config(raw.clone(), &GlobalConfiguration::default());
    // dprint sees no problem: the linter key is an object.
    assert!(resolved.diagnostics.is_empty(), "{:?}", resolved.diagnostics);
    let issues = L4gPluginHandler.config_issues(&raw, &GlobalConfiguration::default(), &resolved.config);
    let paths: Vec<_> = issues.iter().map(|issue| issue.path.join(".")).collect();
    assert_eq!(
      paths,
      ["linter.rules.style", "linter.rules.complexity.noLongSubprogram.options"]
    );
    assert!(issues[0].known_keys.iter().any(|key| key == "noCommentedCode"));
    assert_eq!(issues[1].known_keys, ["maxStatements", "maxDepth"]);
    assert!(issues.iter().all(|issue| issue.severity == Severity::Error));
    // A configuration without a linter key has no issue.
    let config = Configuration::default();
    assert!(
      L4gPluginHandler
        .config_issues(&ConfigKeyMap::new(), &GlobalConfiguration::default(), &config)
        .is_empty()
    );
  }

  #[test]
  fn a_linter_key_that_is_not_an_object_is_a_dprint_diagnostic_and_an_issue() {
    let raw: ConfigKeyMap = serde_json::from_str(r#"{"linter": true}"#).unwrap();
    let resolved = resolve_config(raw.clone(), &GlobalConfiguration::default());
    let names: Vec<_> = resolved.diagnostics.iter().map(|d| d.property_name.as_str()).collect();
    assert_eq!(names, ["linter"]);
    let issues = L4gPluginHandler.config_issues(&raw, &GlobalConfiguration::default(), &resolved.config);
    assert_eq!(issues[0].path, ["linter"]);
  }

  #[derive(Debug)]
  struct Cancelled;

  impl CancellationToken for Cancelled {
    fn is_cancelled(&self) -> bool {
      true
    }
  }

  #[test]
  fn an_oversized_file_and_a_cancelled_call_are_errors_not_traps() {
    let config = Configuration::default();
    let big = "a".repeat(MAX_FILE_BYTES + 1);
    let error = L4gPluginHandler
      .lint(&request(), input(&big, &config, &NullCancellationToken))
      .unwrap_err();
    assert!(error.contains("(4 MiB)"), "{error}");
    let error = L4gPluginHandler
      .fix_all(&request(), input(&big, &config, &NullCancellationToken))
      .unwrap_err();
    assert!(error.contains("(4 MiB)"), "{error}");
    let error = L4gPluginHandler
      .lint(&request(), input(EQUALS_NULL, &config, &Cancelled))
      .unwrap_err();
    assert!(error.contains("cancelled"), "{error}");
    let error = L4gPluginHandler
      .fix_all(&request(), input(EQUALS_NULL, &config, &Cancelled))
      .unwrap_err();
    assert!(error.contains("cancelled"), "{error}");
  }

  #[test]
  fn debug_tree_prints_the_syntax_tree() {
    let config = Configuration::default();
    let tree = L4gPluginHandler
      .debug_tree(input("A = 1\n", &config, &NullCancellationToken))
      .unwrap();
    assert!(tree.starts_with("0: L4G_ROOT@0..6"), "{tree}");
  }
}
