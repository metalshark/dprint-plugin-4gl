//! Runs the spec files under `tests/specs` (dprint-development's format: `== message ==`, the input, `[expect]`, the
//! output), as dprint's own plugins do. A spec file's `~~ key: value ~~` header is the plugin section of
//! `dprint.json`, so the specs pin the plugin's configuration keys and their effect. Formatting itself is tested by
//! the formatter crate.

use dprint_core::configuration::{ConfigKeyMap, ConfigKeyValue, GlobalConfiguration};
use dprint_development::{ParseSpecOptions, RunSpecsOptions, ensure_no_diagnostics, run_specs};
use dprint_plugin_4gl::{format_text, resolve_config};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

fn config_value(key: &str, value: &Value) -> ConfigKeyValue {
  match value {
    Value::Bool(flag) => ConfigKeyValue::from_bool(*flag),
    Value::Number(number) => ConfigKeyValue::from_i32(number.as_i64().and_then(|n| i32::try_from(n).ok()).unwrap()),
    Value::String(text) => ConfigKeyValue::from_str(text),
    other => panic!("{key}: a spec config value is a boolean, number or string, not {other}"),
  }
}

#[test]
fn test_specs() {
  run_specs(
    &PathBuf::from("./tests/specs"),
    &ParseSpecOptions {
      default_file_name: "file.src",
    },
    &RunSpecsOptions {
      fix_failures: false,
      format_twice: true,
    },
    Arc::new(|_path, file_text, range, spec_config| {
      assert!(range.is_none(), "the plugin does not format a range");
      let config: ConfigKeyMap = spec_config
        .iter()
        .map(|(key, value)| (key.clone(), config_value(key, value)))
        .collect();
      let resolved = resolve_config(config, &GlobalConfiguration::default());
      ensure_no_diagnostics(&resolved.diagnostics);
      format_text(file_text, &resolved.config, &|| false).map_err(Into::into)
    }),
    Arc::new(|_, _, _| panic!("tracing isn't supported")),
  )
}
