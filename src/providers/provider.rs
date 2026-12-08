use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::{Depot, DepotConfig, Error};
use crate::config::resolve_path;
use crate::services::key_provider::PassphraseKeyProvider;

/// Registers the depot configuration, service, and commands.
///
/// The `Depot` singleton opens the store when it is first resolved. It reads
/// `DEPOT_PASSPHRASE`; an application that keeps its key elsewhere can register
/// its own `Depot` instance with a [`KeyProvider`](crate::KeyProvider).
pub struct DepotServiceProvider;

impl ServiceProvider for DepotServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));

        app.singleton(|app| async move {
            let (path, passphrase) = {
                let config = app.config();
                let section = config.section::<DepotConfig>();

                (resolve_path(config, section), section.passphrase.clone())
            };

            let passphrase = passphrase.ok_or(Error::MissingPassphrase)?;
            let provider = PassphraseKeyProvider::new(passphrase);
            let depot = Depot::open(path, &provider)?;

            Ok::<Depot, laravel::Error>(depot)
        });
    }
}
