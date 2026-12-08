# Installation

## In an application

Add the crate and register the provider:

```toml
[dependencies]
depot-laravel = "0.2"
```

```rust
use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(depot_laravel::DepotServiceProvider);
    })
```

Then run the application's migrations:

```sh
laravel migrate
```

The package does not select a database driver. The application enables the driver it uses on its
own `laravel-rust` dependency, such as `database-postgres` or `database-sqlite`.

The package registers a route at `/depot`, a namespaced view (`depot::greeting`), and a
stylesheet at `/vendor/depot/depot.css`. Remove or replace them when you replace the
sample.

## While developing the package

Use a path dependency from the playground or another application:

```toml
[dependencies]
depot-laravel = { path = "../depot-laravel-rust" }
```

To test a local checkout against an existing application that already depends on the registry
version, use a temporary patch:

```toml
[patch.crates-io]
depot-laravel = { path = "../depot-laravel-rust" }
```

Do not commit the patch unless the application is intentionally tracking the local checkout.

## Starting from the template

Copy the repository and initialize the names before writing your package:

```sh
cp -r depot-laravel-rust acme-laravel-rust
cd acme-laravel-rust
scripts/init-package.sh acme-laravel acme
```

The script updates the crate, library, provider, config type, command, environment prefix, routes,
views, assets, tests, documentation, and CI. It refuses to run on an already initialized copy.
See [Usage](usage.md) for the pieces it leaves in place.

## Requirements

- Rust 1.99 or newer.
- A database for the playground; the package tests default to SQLite in memory.
- Docker only for the PostgreSQL/MySQL test recipes and the playground database.
