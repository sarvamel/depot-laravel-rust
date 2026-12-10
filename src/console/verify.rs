use std::path::PathBuf;

use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::foundation::Application;
use zeroize::Zeroizing;

use crate::{Depot, DepotConfig, Error};

use super::read_env::read_env;
use super::resolve::resolve;

/// Verify that every record name and value authenticates.
#[command("depot:verify")]
pub async fn verify(
    /// Store root. Defaults to `storage/app/database/depot`.
    #[arg(long)]
    path: Option<PathBuf>,
    /// Read the passphrase from this environment variable instead of a prompt.
    #[arg(long)]
    passphrase_env: Option<String>,
    section: Section<DepotConfig>,
    app: &Application,
    console: &mut Console,
) -> laravel::Result<()> {
    let path = resolve(app, &section, path);

    let passphrase = match &passphrase_env {
        Some(name) => read_env(name)?,
        None => Zeroizing::new(console.password("Passphrase").required(true).await?),
    };

    let depot = Depot::open_with_passphrase(&path, passphrase.as_str())?;
    let report = depot.verify()?;

    if report.is_ok() {
        console.success(format!("Verified {} record(s).", report.records));

        return Ok(());
    }

    for error in &report.errors {
        console.error(error);
    }

    Err(Error::VerificationFailed(report.unreadable).into())
}
