//! Reading of the YAML configuration: `config/config.yml` (prod), overridden by
//! `config/config-<profile>.yml` when a profile is active.

use std::path::Path;

use config::{Config, ConfigError, File};
use serde::Deserialize;

const PROFILE_ENV_VAR: &str = "APP_PROFILE";

#[derive(Debug, Deserialize)]
pub(crate) struct Settings {
    pub(crate) server: ServerSettings,
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "read by the forwarding, not built yet")
    )]
    pub(crate) navigator: NavigatorSettings,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ServerSettings {
    pub(crate) host: String,
    pub(crate) port: u16,
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "read by the forwarding, not built yet")
    )]
    pub(crate) body_limit_bytes: usize,
}

#[derive(Debug, Deserialize)]
pub(crate) struct NavigatorSettings {
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "read by the forwarding, not built yet")
    )]
    pub(crate) url: String,
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "read by the forwarding, not built yet")
    )]
    pub(crate) upstream_timeout_seconds: u64,
}

/// Reads `config/` of the working directory, with the profile named by `APP_PROFILE`
/// (prod if unset or empty).
pub(crate) fn load_from_env() -> Result<Settings, ConfigError> {
    let profile = std::env::var(PROFILE_ENV_VAR)
        .ok()
        .filter(|profile| !profile.is_empty());
    load(Path::new("config"), profile.as_deref())
}

/// Loads `config.yml` from `config_dir`, then the `profile` overrides if there is a profile.
fn load(config_dir: &Path, profile: Option<&str>) -> Result<Settings, ConfigError> {
    let mut builder = Config::builder().add_source(File::from(config_dir.join("config.yml")));
    if let Some(profile) = profile {
        builder = builder.add_source(File::from(config_dir.join(format!("config-{profile}.yml"))));
    }
    builder.build()?.try_deserialize()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_applies_the_local_profile_on_top_of_the_default_config() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("config");

        let settings = load(&dir, Some("local")).expect("local profile loads");

        assert_eq!(settings.server.host, "127.0.0.1");
        assert_eq!(settings.server.port, 8080);
        assert_eq!(settings.server.body_limit_bytes, 1_048_576);
        assert_eq!(settings.navigator.url, "http://127.0.0.1:8081");
        assert_eq!(settings.navigator.upstream_timeout_seconds, 30);
        let prod_alone = load(&dir, None).expect_err("prod alone must fail without navigator.url");
        assert!(
            prod_alone.to_string().contains("url"),
            "unexpected error: {prod_alone}"
        );
    }
}
