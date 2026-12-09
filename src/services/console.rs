use std::path::PathBuf;

use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::foundation::Application;
use zeroize::Zeroizing;

use crate::config::resolve_path;
use crate::{Depot, DepotConfig, Error};

/// Create the keyring for a new depot store.
#[command("depot:init")]
pub async fn init(
    /// Store root. Defaults to `storage/app/database/depot`.
    #[arg(long)]
    path: Option<PathBuf>,
    /// Read the new passphrase from this environment variable instead of a prompt.
    #[arg(long)]
    passphrase_env: Option<String>,
    section: Section<DepotConfig>,
    app: &Application,
    console: &mut Console,
) -> laravel::Result<()> {
    let path = resolve(app, &section, path);

    let first = match &passphrase_env {
        Some(name) => read_env(name)?,
        None => Zeroizing::new(console.password("Choose a passphrase").required(true).await?),
    };

    if passphrase_env.is_none() {
        let second = console.password("Repeat the passphrase").required(true).await?;

        if first.as_str() != second {
            return Err(Error::PassphraseMismatch.into());
        }
    }

    let depot = Depot::create(&path, first.as_str())?;

    console.success(format!("Initialized a depot store at {}.", depot.path().display()));

    Ok(())
}

/// Re-wrap the master key with a new passphrase.
#[command("depot:rekey")]
pub async fn rekey(
    /// Store root. Defaults to `storage/app/database/depot`.
    #[arg(long)]
    path: Option<PathBuf>,
    /// Read the current passphrase from this environment variable.
    #[arg(long)]
    passphrase_env: Option<String>,
    /// Read the new passphrase from this environment variable instead of a prompt.
    #[arg(long)]
    new_passphrase_env: Option<String>,
    section: Section<DepotConfig>,
    app: &Application,
    console: &mut Console,
) -> laravel::Result<()> {
    let path = resolve(app, &section, path);

    let old = match &passphrase_env {
        Some(name) => read_env(name)?,
        None => Zeroizing::new(console.password("Current passphrase").required(true).await?),
    };

    let new = match &new_passphrase_env {
        Some(name) => read_env(name)?,
        None => Zeroizing::new(console.password("New passphrase").required(true).await?),
    };

    if new_passphrase_env.is_none() {
        let repeated = console.password("Repeat the new passphrase").required(true).await?;

        if new.as_str() != repeated {
            return Err(Error::PassphraseMismatch.into());
        }
    }

    Depot::rekey(&path, old.as_str(), new.as_str())?;

    console.success("Rewrapped the depot master key. Records were not changed.");

    Ok(())
}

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

fn resolve(app: &Application, section: &DepotConfig, path: Option<PathBuf>) -> PathBuf {
    path.unwrap_or_else(|| resolve_path(app.config(), section))
}

fn read_env(name: &str) -> laravel::Result<Zeroizing<String>> {
    let value = std::env::var(name).map_err(|_| Error::MissingPassphrase)?;

    if value.is_empty() {
        return Err(Error::MissingPassphrase.into());
    }

    Ok(Zeroizing::new(value))
}
