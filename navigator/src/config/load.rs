use std::path::Path;

use anyhow::Result;
use config::{Config as ConfigSource, File};
use serde::Deserialize;

const PROFILE_ENV: &str = "APP_PROFILE";

#[derive(Debug, Deserialize)]
pub(crate) struct Config {
    pub(crate) server: ServerConfig,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ServerConfig {
    pub(crate) host: String,
    pub(crate) port: u16,
}

/// Reads `config/` of the working directory, with the profile named by `APP_PROFILE` (prod if unset).
pub(crate) fn load_from_env() -> Result<Config> {
    let profile = std::env::var(PROFILE_ENV).ok().filter(|p| !p.is_empty());
    load(Path::new("config"), profile.as_deref())
}

/// `config.yml`, then `config-<profile>.yml` on top of it when a profile is given.
fn load(dir: &Path, profile: Option<&str>) -> Result<Config> {
    let mut builder = ConfigSource::builder().add_source(File::from(dir.join("config.yml")));
    if let Some(profile) = profile {
        builder = builder.add_source(File::from(dir.join(format!("config-{profile}.yml"))));
    }
    Ok(builder.build()?.try_deserialize()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config_dir() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("config")
    }

    #[test]
    fn load_reads_prod_alone_and_local_on_top_of_it() {
        let prod = load(&config_dir(), None).unwrap();
        let local = load(&config_dir(), Some("local")).unwrap();

        assert_eq!(prod.server.host, "0.0.0.0");
        assert_eq!(local.server.host, "127.0.0.1");
        assert_eq!(local.server.port, prod.server.port);
    }
}
