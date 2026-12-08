use std::{fmt, path::PathBuf};

use laravel::config::{Config, Section};

/// Configuration for the depot store, read from `DEPOT_*` environment variables.
///
/// When `DEPOT_PATH` is unset, the store lives at
/// `storage/app/database/depot` under the application's base path.
/// `DEPOT_PASSPHRASE` is used only by the service provider; the commands prompt
/// for a passphrase unless `--passphrase-env` is passed.
#[derive(Clone, Section)]
pub struct DepotConfig {
    /// The store root.
    #[env("DEPOT_PATH")]
    pub path: Option<PathBuf>,
    /// The passphrase that opens the store at startup.
    #[env("DEPOT_PASSPHRASE")]
    pub passphrase: Option<String>,
}

impl fmt::Debug for DepotConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DepotConfig")
            .field("path", &self.path)
            .field("passphrase", &self.passphrase.as_ref().map(|_| "[redacted]"))
            .finish()
    }
}

pub(crate) fn resolve_path(config: &Config, section: &DepotConfig) -> PathBuf {
    section
        .path
        .clone()
        .unwrap_or_else(|| config.app.storage_path("app/database/depot"))
}
