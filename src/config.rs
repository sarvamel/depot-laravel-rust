use laravel::config::Section;

/// Configuration for the package, read from `DEPOT_*` environment variables.
#[derive(Clone, Debug, Section)]
pub struct DepotConfig {
    /// The greeting printed by the sample command and rendered by the sample route.
    #[env("DEPOT_GREETING", default = "Hello from depot")]
    pub greeting: String,
}
