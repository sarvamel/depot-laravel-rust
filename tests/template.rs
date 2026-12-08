//! Integration tests for the package template.

mod common;

use laravel::db;
use laravel::testing::prelude::*;

use everything_laravel::{EmptyName, ExampleRecord, Greeting};

#[laravel::test(app = common::create)]
async fn package_migrations_create_their_tables(_app: Application) -> laravel::Result<()> {
    let name = "first";

    db::query!("INSERT INTO example_records (name) VALUES ({name})")
        .insert()
        .await?;

    let count = db::query!("SELECT COUNT(*) FROM example_records")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    assert_eq!(count, 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_provider_registers_its_command(app: Application) {
    app.command("everything:greet")
        .await
        .assert_successful()
        .assert_output_contains("Hello from everything");
}

#[laravel::test(app = common::create)]
async fn the_command_accepts_a_name(app: Application) {
    app.command("everything:greet --name Taylor")
        .await
        .assert_successful()
        .assert_output_contains("Hello from everything, Taylor!");
}

#[laravel::test(app = common::create)]
async fn the_command_rejects_an_empty_name(app: Application) {
    app.command_args(["everything:greet", "--name", ""])
        .await
        .assert_failed()
        .assert_error_output_contains("can't be empty");
}

#[laravel::test]
async fn the_config_reads_the_environment() {
    let app = common::configure()
        .with_envs([("EVERYTHING_GREETING", "Hi from tests")])
        .create();

    app.command("everything:greet")
        .await
        .assert_successful()
        .assert_output_contains("Hi from tests");
}

#[laravel::test(app = common::create)]
async fn the_package_route_renders_its_view(app: Application) {
    app.get("/everything")
        .await
        .assert_ok()
        .assert_view_is("everything::greeting")
        .assert_see("Hello from everything");
}

#[laravel::test(app = common::create)]
async fn the_package_route_greets_a_name(app: Application) {
    app.get("/everything?name=Taylor")
        .await
        .assert_ok()
        .assert_see("Hello from everything, Taylor!");
}

#[laravel::test(app = common::create)]
async fn the_package_route_greets_a_name_in_the_path(app: Application) {
    app.get("/everything/Taylor")
        .await
        .assert_ok()
        .assert_see("Hello from everything, Taylor!");
}

#[laravel::test(app = common::create)]
async fn the_package_route_returns_the_error_status(app: Application) {
    app.get("/everything/%20")
        .await
        .assert_unprocessable()
        .assert_error::<EmptyName>();
}

#[laravel::test(app = common::create)]
async fn the_package_serves_its_asset(app: Application) {
    app.get("/vendor/everything/everything.css")
        .await
        .assert_ok()
        .assert_header("content-type", "text/css")
        .assert_see("font-family");
}

#[laravel::test(app = common::create)]
async fn the_package_registers_its_scheduled_task(app: Application) {
    app.command("schedule:list")
        .await
        .assert_successful()
        .assert_output_contains("everything:greet");
}

#[laravel::test(app = common::create)]
async fn example_records_can_be_created_with_the_model(_app: Application) -> laravel::Result<()> {
    let record = ExampleRecord::factory().create().await?;

    assert!(!record.name.is_empty());

    let count = ExampleRecord::query().count().await?;

    assert_eq!(count, 1);

    Ok(())
}

#[test]
fn empty_names_are_rejected() {
    let greeting = Greeting::new("Hello");

    assert!(greeting.for_name(Some(" ")).is_err());
}
