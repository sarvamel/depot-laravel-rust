use std::path::PathBuf;

use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::foundation::Application;
use zeroize::Zeroizing;

use crate::{Depot, DepotConfig, Error};

use super::read_env::read_env;
use super::resolve::resolve;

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
