use std::path::PathBuf;

use laravel::config::Config;

use crate::config::DepotConfig;

pub(crate) fn resolve_path(config: &Config, section: &DepotConfig) -> PathBuf {
    section
        .path
        .clone()
        .unwrap_or_else(|| config.app.storage_path("app/database/depot"))
}
