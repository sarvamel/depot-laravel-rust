# Usage

## Configuration

Configuration sections are registered by the provider and read from the environment:

```rust
#[derive(Clone, Debug, Section)]
pub struct EverythingConfig {
    #[env("EVERYTHING_GREETING", default = "Hello from everything")]
    pub greeting: String,
}
```

Applications can override individual fields in `src/app.rs`:

```rust
.with_config(|config, _| {
    config.section_mut::<EverythingConfig>().greeting = "Hello".into();
})
```

Prefer a package-specific environment prefix (`EVERYTHING_`, then your package's prefix) over
generic names such as `GREETING`. Tests can override the environment without touching the shell:

```rust
common::configure()
    .with_envs([("EVERYTHING_GREETING", "Hi from tests")])
    .create()
```

## Services

Register a singleton next to its type with `#[singleton]`. The function's arguments are resolved
from the container, so it can take configuration sections and other services:

```rust
#[singleton]
async fn greeting(config: Section<EverythingConfig>) -> laravel::Result<Greeting> {
    Ok(Greeting::new(config.greeting.clone()))
}
```

Handlers and commands then ask for `Inject<Greeting>`. Use `#[bind]` instead when every resolution
should build a fresh value. See the Laravel for Rust container documentation for trait contracts
and factory closures.

## Commands

Commands declared with `#[command]` are registered by `app.discover(env!("CARGO_CRATE_NAME"))` in
the provider:

```rust
#[command("everything:greet")]
pub async fn greet(
    #[arg(long)]
    name: Option<String>,
    greeting: Inject<Greeting>,
    console: &mut Console,
) -> laravel::Result<()> {
    let message = greeting.for_name(name.as_deref())?;

    console.line(message.as_str());

    Ok(())
}
```

Test them through the application:

```rust
app.command("everything:greet --name Taylor")
    .await
    .assert_successful()
    .assert_output_contains("Hello from everything, Taylor!");
```

`app.command` splits shell-like quoting without invoking a shell. Use `app.command_args` when an
argument must be passed exactly as written, such as an empty string.

## Routes, views, and assets

The provider registers routes, a view namespace, and package assets:

```rust
app.views()
    .namespace("everything", laravel::embed!("resources/views"));

app.routing()
    .assets("everything", laravel::embed!("public"))
    .web(|route| {
        route.get("/everything", crate::http::greet);
        route.get("/everything/{name}", crate::http::greet_name);
    });
```

Read query-string input through a typed struct:

```rust
#[laravel::query]
pub struct GreetQuery {
    pub name: Option<String>,
}
```

Render a namespaced view from a handler:

```rust
pub async fn greet(
    Query(query): Query<GreetQuery>,
    greeting: Inject<Greeting>,
) -> laravel::Result<View> {
    let message = greeting.for_name(query.name.as_deref())?;

    Ok(view("everything::greeting", data! { greeting => message }))
}
```

Reference an embedded asset in a template:

```html
<link rel="stylesheet" href="{{ vendor_asset("everything", "everything.css") }}">
```

Laravel serves it from `/vendor/everything/everything.css` and adds a content hash to the URL.
`build.rs` watches the embedded directories so new files trigger a rebuild.

## Scheduling

Register scheduled tasks in the provider:

```rust
app.schedule()
    .command("everything:greet")
    .daily_at("08:00");
```

`schedule:list` shows the expression and next run time, and `schedule:work` runs the scheduler.
Tasks can also use callbacks, jobs, frequency constraints, overlap locks, and lifecycle hooks. See
the Laravel for Rust scheduling documentation for the full API.

## Errors

Define a typed error with `thiserror` and `#[derive(Status)]`:

```rust
#[derive(Debug, thiserror::Error, Status)]
#[error("The greeting name can't be empty.")]
#[status(422)]
pub struct EmptyName;
```

A handler can return it through `laravel::Result`:

```rust
let message = greeting.for_name(query.name.as_deref())?;
```

The application maps the error to a `422` response. `app.errors().dont_report::<EmptyName>()` keeps
expected validation-style failures out of the error reporter. Use `app.errors()` for custom
rendering, reporting, and status mapping.

## Models and factories

Models map to a table and factories build test data:

```rust
#[model]
pub struct ExampleRecord {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(ExampleRecord)]
pub struct ExampleRecordFactory;

impl ExampleRecordFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ExampleRecord> {
        create!(ExampleRecord {
            name: fake.sentence(),
        })
    }
}
```

Create and query records through the model:

```rust
let record = ExampleRecord::factory().create().await?;
let count = ExampleRecord::query().count().await?;
```

`create!` fills generated keys, timestamps, and database defaults. `find_or_fail` returns a
`ModelNotFound` error that Laravel turns into a `404`.

## Migrations

Place migrations in `database/migrations/`. The provider registers the directory and `build.rs`
watches it, so adding a file triggers a rebuild.

Each migration is a function that receives the current transaction:

```rust
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("example_records", |table| {
            table.id();
            table.string("name");
            table.timestamps();
        })
        .await
}
```

Test-only host tables, such as `users`, live in `tests/database/migrations/` and are registered in
`tests/common/mod.rs`. They are not part of the published package.

## Testing

`tests/common/mod.rs` builds a fresh application per test and calls `refresh_database`. Local runs
use SQLite in memory; setting `TEST_DATABASE_URL` switches to another database for the same test
suite:

```sh
TEST_DATABASE_URL=postgres://postgres:password@127.0.0.1:5433/package_test \
    cargo test -p everything-laravel --all-targets --features postgres

TEST_DATABASE_URL=mysql://root:password@127.0.0.1:3307/package_test \
    cargo test -p everything-laravel --all-targets --features mysql
```

The user must be allowed to create databases because each test borrows its own copy.

Use the application test helpers to exercise the package through HTTP and the console:

```rust
#[laravel::test(app = common::create)]
async fn the_package_route_renders_its_view(app: Application) {
    app.get("/everything")
        .await
        .assert_ok()
        .assert_view_is("everything::greeting")
        .assert_see("Hello from everything");
}
```

`assert_view_is`, `assert_see`, `assert_error`, `assert_status`, `assert_header`, and the command
assertions cover the template's examples. The template-initialization CI job copies the repository,
runs `scripts/init-package.sh`, and runs the renamed test suite, so the script cannot silently rot.
