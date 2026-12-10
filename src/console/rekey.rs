use std::path::PathBuf;

use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::foundation::Application;
use zeroize::Zeroizing;

use crate::{Depot, DepotConfig, Error};

use super::read_env::read_env;
use super::resolve::resolve;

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
