//! The dprint plugin handler: plugin information, configuration resolution and `format`.
//!
//! The handler is stateless: each call parses and formats from scratch, and nothing is kept between files.

use crate::configuration::{Configuration, resolve_config};
use crate::format_text::{FormatFailure, decode, format_text};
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

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
dprint_core::generate_plugin_code!(L4gPluginHandler, L4gPluginHandler);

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
