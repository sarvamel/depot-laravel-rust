use std::path::PathBuf;

use laravel::foundation::Application;

use crate::config::DepotConfig;
use crate::support::resolve_path;

pub(super) fn resolve(app: &Application, section: &DepotConfig, path: Option<PathBuf>) -> PathBuf {
    path.unwrap_or_else(|| resolve_path(app.config(), section))
}
