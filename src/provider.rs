use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::EmptyName;

/// Registers the package's configuration, migrations, commands, routes, views,
/// assets, schedule, and error handling.
pub struct DepotServiceProvider;

impl ServiceProvider for DepotServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(laravel::db::migrations!("database/migrations"));

        app.views().namespace("depot", laravel::embed!("resources/views"));

        app.routing()
            .assets("depot", laravel::embed!("public"))
            .web(|route| {
                route.get("/depot", crate::http::greet);
                route.get("/depot/{name}", crate::http::greet_name);
            });

        app.schedule().command("depot:greet").daily_at("08:00");

        app.errors().dont_report::<EmptyName>();

        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
