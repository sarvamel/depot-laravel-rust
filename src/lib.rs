//! A database-backed package template for Laravel for Rust.
//!
//! `EverythingServiceProvider` registers configuration, migrations, commands,
//! routes, views, assets, scheduled tasks, and error handling. Copy this package
//! when starting a new package, then replace the sample greeting, route, and
//! `example_records` table.
//!
//! ```no_run
//! use laravel::Application;
//! use everything_laravel::EverythingServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(EverythingServiceProvider);
//!     })
//!     .create();
//! ```
//!
//! See `docs/` and the repository README for the development environment.

mod config;
mod console;
mod error;
mod greeting;
/// HTTP handlers exposed by the package.
pub mod http;
mod models;
mod provider;

pub use config::EverythingConfig;
pub use error::EmptyName;
pub use greeting::Greeting;
pub use models::{ExampleRecord, ExampleRecordFactory};
pub use provider::EverythingServiceProvider;
