# Installation

## In an application

```toml
[dependencies]
depot-laravel = "0.1"
laravel-rust = { version = "0.2.0", default-features = false }
```

Add the provider:

```rust
use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(depot_laravel::DepotServiceProvider);
    });
```

The provider registers the configuration section, the `Depot` singleton, and the `depot:*`
commands. It does not register routes, views, assets, migrations, or a schedule, and it does not
enable a database driver.

## Configuration

| Variable | Meaning |
|----------|---------|
| `DEPOT_PATH` | Store root. Defaults to `storage/app/database/depot` under `APP_BASE_PATH`. |
| `DEPOT_PASSPHRASE` | Passphrase used by the `Depot` singleton at startup. |

`DEPOT_PASSPHRASE` is read when the container first resolves `Depot`. If it is missing, that
resolution fails; the application can still start and serve work that does not use the store.

The passphrase is configuration, not a per-request secret. Prefer a process manager secret or a
file-mounted environment variable over a shell export that lands in history.

## First run

Create the keyring:

```sh
cargo run -- depot:init
```

Run this once per store. The command asks for the passphrase twice and refuses to overwrite an
existing keyring. In a deployment script, pass `--passphrase-env NAME`; the command reads the
passphrase from that environment variable instead of prompting.

Verify the store:

```sh
DEPOT_PASSPHRASE=... cargo run -- depot:verify --passphrase-env DEPOT_PASSPHRASE
```

## Requirements

- Rust 1.99 or newer.
- A Tokio runtime for the async collection methods; the framework provides one.
- A writable storage directory.
- Unix permissions are applied on Unix. Other platforms get atomic writes and encryption but not
  the `0600`/`0700` modes.

## While developing the package

Use a path dependency from an application or the playground:

```toml
[dependencies]
depot-laravel = { path = "../depot-laravel-rust" }
```

To test a local checkout against an application that already depends on the registry version, use
a temporary patch:

```toml
[patch.crates-io]
depot-laravel = { path = "../depot-laravel-rust" }
```

Do not commit the patch unless the application intentionally tracks the checkout.
