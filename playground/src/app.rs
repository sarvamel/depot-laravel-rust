use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use depot_laravel::DepotServiceProvider;

pub(crate) fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(DepotServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", home);
            });
        })
}

async fn home() -> &'static str {
    "depot playground"
}

#[cfg(test)]
mod tests {
    use super::*;
    use depot_laravel::{Depot, Error};
    use laravel::testing::prelude::*;

    const PASSPHRASE: &str = "playground passphrase";

    fn create() -> Application {
        let root = std::env::temp_dir().join("depot-laravel-playground");

        if !root.join(".depot").join("keyring.json").exists() {
            match Depot::create(&root, PASSPHRASE) {
                Ok(_) | Err(Error::AlreadyInitialized(_)) => {}
                Err(error) => panic!("cannot initialize the playground store: {error}"),
            }
        }

        configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_envs([
                ("DEPOT_PATH", root.to_string_lossy().as_ref()),
                ("DEPOT_PASSPHRASE", PASSPHRASE),
            ])
            .create()
    }

    #[laravel::test(app = create)]
    async fn the_home_route_responds(app: Application) {
        app.get("/").await.assert_ok().assert_see("depot playground");
    }

    #[laravel::test(app = create)]
    async fn the_provider_opens_the_store(app: Application) -> laravel::Result<()> {
        let depot = app.resolve::<Depot>().await;
        let values = depot.collection::<String>("values");

        values.put("hello", &"world".to_owned()).await?;

        assert_eq!(values.get("hello").await?, Some("world".to_owned()));

        Ok(())
    }

    #[laravel::test(app = create)]
    async fn the_provider_registers_the_commands(app: Application) {
        app.command("depot:verify --passphrase-env DEPOT_TEST_MISSING_PASSPHRASE")
            .await
            .assert_failed()
            .assert_error_output_contains("DEPOT_PASSPHRASE is not set");
    }
}
