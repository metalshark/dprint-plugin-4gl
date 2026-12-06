//! `schema.json` is written by hand, as in dprint's own plugins. These tests tie it to `resolve_config`: the schema
//! and the plugin name the same keys, each key's type, default, bounds and choices are the ones the code has, and a
//! value the schema allows is accepted while one it does not is reported. The `linter` key, which only Biome reads,
//! names every group and rule of the analyzer.

use biome_l4g_formatter::{IndentWidth, LineWidth};
use dprint_core::configuration::{ConfigKeyMap, ConfigKeyValue, GlobalConfiguration};
use dprint_plugin_4gl::configuration::{MAX_BLANK_LINES, resolve_config};
use serde_json::{Map, Value};

/// Keys dprint reads itself and removes before the plugin sees its section, and the lint settings, which are not
/// part of the resolved formatting configuration (they are tested on their own below).
const HOST_KEYS: [&str; 3] = ["locked", "associations", "linter"];

fn schema() -> Value {
  serde_json::from_str(include_str!("../../../schema.json")).expect("schema.json is JSON")
}

fn schema_properties() -> Map<String, Value> {
  let mut properties = schema()["properties"]
    .as_object()
    .expect("schema.json has properties")
    .clone();
  properties.retain(|key, _| !HOST_KEYS.contains(&key.as_str()));
  properties
}

/// Resolves a section with the one key set: the resolved configuration as JSON, and the keys with a diagnostic.
fn resolve(key: &str, value: ConfigKeyValue) -> (Value, Vec<String>) {
  let config = std::iter::once((key.to_string(), value)).collect::<ConfigKeyMap>();
  let resolved = resolve_config(config, &GlobalConfiguration::default());
  let keys = resolved.diagnostics.into_iter().map(|d| d.property_name).collect();
  (
    serde_json::to_value(resolved.config).expect("the configuration serialises"),
    keys,
  )
}

fn from_json(value: &Value) -> ConfigKeyValue {
  match value {
    Value::Bool(flag) => ConfigKeyValue::from_bool(*flag),
    Value::Number(number) => ConfigKeyValue::from_i32(number.as_i64().unwrap().try_into().unwrap()),
    Value::String(text) => ConfigKeyValue::from_str(text),
    other => panic!("no config value for {other}"),
  }
}

fn bound(property: &Value, name: &str) -> i64 {
  property[name]
    .as_i64()
    .unwrap_or_else(|| panic!("the schema has no {name}"))
}

#[test]
fn the_schema_and_the_plugin_name_the_same_keys_with_the_same_types_and_defaults() {
  let resolved = serde_json::to_value(resolve_config(ConfigKeyMap::new(), &GlobalConfiguration::default()).config)
    .expect("the configuration serialises");
  let properties = schema_properties();
  let mut resolved_keys: Vec<_> = resolved.as_object().unwrap().keys().collect();
  let mut schema_keys: Vec<_> = properties.keys().collect();
  resolved_keys.sort();
  schema_keys.sort();
  assert_eq!(resolved_keys, schema_keys);
  for (key, property) in &properties {
    assert_eq!(property["default"], resolved[key], "default of {key}");
    let type_matches = match property["type"].as_str().expect("every property has a type") {
      "boolean" => resolved[key].is_boolean(),
      "integer" => resolved[key].is_i64() || resolved[key].is_u64(),
      "string" => resolved[key].is_string(),
      other => panic!("{key} has type {other}"),
    };
    assert!(type_matches, "type of {key}: {}", property["type"]);
    // Setting a key to its own default is accepted and changes nothing.
    let (again, diagnostics) = resolve(key, from_json(&property["default"]));
    assert!(diagnostics.is_empty(), "{key}: {diagnostics:?}");
    assert_eq!(again, resolved, "{key}");
  }
}

#[test]
fn every_choice_in_the_schema_is_accepted_and_nothing_else_is() {
  for (key, property) in schema_properties() {
    let Some(choices) = property["oneOf"].as_array() else {
      continue;
    };
    for choice in choices {
      let (resolved, diagnostics) = resolve(&key, ConfigKeyValue::from_str(choice["const"].as_str().unwrap()));
      assert!(diagnostics.is_empty(), "{key} = {}", choice["const"]);
      assert_eq!(resolved[&key], choice["const"], "{key} keeps the choice it was given");
    }
    let (_, diagnostics) = resolve(&key, ConfigKeyValue::from_str("not-a-choice"));
    assert_eq!(diagnostics, [key.as_str()], "{key} reports a value outside its choices");
  }
}

#[test]
fn the_numeric_bounds_in_the_schema_are_the_codes() {
  let properties = schema_properties();
  for (key, min, max) in [
    ("lineWidth", i64::from(LineWidth::MIN), i64::from(LineWidth::MAX)),
    ("indentWidth", i64::from(IndentWidth::MIN), i64::from(IndentWidth::MAX)),
    ("maxBlankLines", 0, i64::from(MAX_BLANK_LINES)),
  ] {
    let property = &properties[key];
    assert_eq!(
      (bound(property, "minimum"), bound(property, "maximum")),
      (min, max),
      "{key}"
    );
    for accepted in [min, max] {
      let (resolved, diagnostics) = resolve(key, ConfigKeyValue::from_i32(accepted.try_into().unwrap()));
      assert!(diagnostics.is_empty(), "{key} = {accepted}");
      assert_eq!(resolved[key], accepted, "{key}");
    }
    for rejected in [min - 1, max + 1] {
      let (_, diagnostics) = resolve(key, ConfigKeyValue::from_i32(rejected.try_into().unwrap()));
      assert_eq!(diagnostics, [key], "{key} = {rejected}");
    }
  }
}

#[test]
fn the_linter_key_names_every_group_and_rule_and_the_rules_with_options() {
  let schema = schema();
  let linter = &schema["properties"]["linter"];
  let rules = linter["properties"]["rules"]["properties"]
    .as_object()
    .expect("linter.rules has properties");
  let mut groups: Vec<_> = rules
    .keys()
    .filter(|key| *key != "recommended")
    .map(String::as_str)
    .collect();
  groups.sort_unstable();
  assert_eq!(groups, dprint_plugin_4gl::linter::groups());
  for group in dprint_plugin_4gl::linter::groups() {
    let properties = rules[group]["anyOf"][1]["properties"]
      .as_object()
      .unwrap_or_else(|| panic!("{group} lists its rules"));
    let mut names: Vec<_> = properties
      .keys()
      .filter(|key| *key != "recommended")
      .map(String::as_str)
      .collect();
    names.sort_unstable();
    let mut expected: Vec<_> = dprint_plugin_4gl::linter::rules()
      .iter()
      .filter(|rule| rule.group == group)
      .map(|rule| rule.name)
      .collect();
    expected.sort_unstable();
    assert_eq!(names, expected, "{group}");
    for name in expected {
      let has_options = dprint_plugin_4gl::linter::rule_options(name, &Value::Object(Map::new())).is_some();
      let reference = if has_options { "ruleWithOptions" } else { "rule" };
      assert_eq!(
        properties[name]["$ref"],
        format!("#/properties/linter/definitions/{reference}"),
        "{group}/{name}"
      );
    }
  }
  // The levels are the ones the plugin reads.
  let levels: Vec<_> = linter["definitions"]["level"]["oneOf"]
    .as_array()
    .unwrap()
    .iter()
    .map(|choice| choice["const"].as_str().unwrap())
    .collect();
  assert_eq!(levels, dprint_plugin_4gl::linter::Level::NAMES);
}
