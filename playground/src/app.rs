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
    use laravel::testing::prelude::*;

    fn create() -> Application {
        configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_envs([("DB_CONNECTION", "sqlite"), ("DATABASE_URL", "sqlite::memory:")])
            .create()
    }

    #[laravel::test(app = create)]
    async fn the_home_route_responds(app: Application) {
        app.get("/").await.assert_ok().assert_see("depot playground");
    }

    #[laravel::test(app = create)]
    async fn the_package_route_is_registered(app: Application) {
        app.get("/depot")
            .await
            .assert_ok()
            .assert_see("Hello from depot");
    }
}
