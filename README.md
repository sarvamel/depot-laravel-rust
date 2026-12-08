# everything-laravel-rust

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-lockup-dark.svg">
    <img src="assets/logo-lockup.svg" alt="everything" width="420">
  </picture>
</p>

A working starting point for building [Laravel for Rust](https://crates.io/crates/laravel-rust)
packages. It is also the development environment: a package crate, a test harness that runs on
SQLite, PostgreSQL, and MySQL, a playground application, Docker services, `just` recipes, and CI.

The sample feature is deliberately small but complete. It demonstrates the pieces almost every
package needs: a singleton service, typed configuration, a discovered command with arguments, a
migration, a model and factory, routes, a namespaced view, a package asset, a scheduled task, and a
typed error with an HTTP status. Delete the sample when you start your package. See
[`docs/introduction.md`](docs/introduction.md), [`docs/installation.md`](docs/installation.md), and
[`docs/usage.md`](docs/usage.md) for the package API walkthrough.

## Naming

The three names have separate jobs:

| Identity | Name | Used for |
| --- | --- | --- |
| GitHub repository | `everything-laravel-rust` | clone URLs, repository metadata, checkout directory |
| Crate | `everything-laravel` | Cargo dependency, `cargo -p`, imports (`everything_laravel`) |
| Self-reference | `everything` | commands (`everything:greet`), environment variables (`EVERYTHING_*`), route and view namespaces, types (`EverythingServiceProvider`, `EverythingConfig`) |

## Layout

```text
.
├── Cargo.toml                  # the package crate, plus the playground workspace member
├── build.rs                    # rebuilds when embedded files change
├── assets/                     # repository logo and brand assets
├── src/
│   ├── lib.rs                  # public API and a doctest
│   ├── config.rs               # example config section (EVERYTHING_GREETING)
│   ├── console.rs              # example discovered command (everything:greet --name)
│   ├── error.rs                # example thiserror/Status error
│   ├── greeting.rs             # example singleton service
│   ├── http.rs                 # example route handlers and query extraction
│   ├── models.rs               # example model and factory
│   └── provider.rs             # config, migrations, routes, views, assets, schedule, errors
├── database/migrations/        # the package's migrations
├── resources/views/            # namespaced package views
├── public/                     # package assets served under /vendor/everything/
├── tests/
│   ├── common/mod.rs           # test application, SQLite/PostgreSQL/MySQL switch
│   ├── database/migrations/    # host tables needed by tests (users)
│   └── template.rs             # package integration tests
├── playground/                 # real Laravel application wired to the package
├── docs/
├── docker-compose.yml          # PostgreSQL 18 on :5433, MySQL 8.4 on :3307, Redis on :6380
└── justfile
```

## Requirements

- Rust 1.99 or newer (the crate's MSRV; CI tests it).
- Docker, only if you want the PostgreSQL or MySQL tests, or the playground database.

## Quick start

```sh
# SQLite tests, no Docker required
cargo test -p everything-laravel --all-targets --features sqlite

# Playground
just db-up
just setup          # creates playground/.env from .env.example and generates APP_KEY
just migrate
just serve
```

`just` is optional; the equivalent commands are in the `justfile`. `just setup` runs the
playground binary (`cargo run -p playground -- key:generate`), not a separately installed `laravel`
command.

## Tests

Package tests never depend on a running database by default:

- Local: SQLite in memory, selected in `tests/common/mod.rs`.
- CI: separate `postgres` and `mysql` jobs set `TEST_DATABASE_URL` and run with the matching feature.

```sh
just test           # SQLite + doctests
just test-pg        # PostgreSQL (starts Docker)
just test-mysql     # MySQL (starts Docker)
just test-playground
just test-template  # copies the repo, runs scripts/init-package.sh, tests the copy
just lint           # fmt + clippy
just docs           # rustdoc with warnings denied
just publish-dry-run
just ci             # the checks a pull request runs
just ci-full        # ci + PostgreSQL + MySQL + template initialization
```

`refresh_database` gives each test an isolated database copy. The PostgreSQL and MySQL users
therefore need permission to create databases; the Docker Compose users are superusers.

The template test is also a CI job. It proves that `scripts/init-package.sh` produces a crate that
still builds and passes its tests after renaming the package, provider, config type, command, view
namespace, routes, assets, and environment prefix.

## Playground

`playground/` is a minimal Laravel application that registers `EverythingServiceProvider`. Use it
to check migrations, routes, middleware, policies, and eventually Inertia pages in a real app.

```sh
just db-up
just setup
just migrate
just serve
```

The development stack exposes PostgreSQL on port `5433`, MySQL on `3307`, and Redis on `6380` so it
does not collide with a local Laravel application using the default ports. The playground uses
PostgreSQL by default; change `playground/.env` if your services live elsewhere.

## Starting a new package

The repository is the template. Copy it, then rename the package:

```sh
cp -r everything-laravel-rust my-package-rust
cd my-package-rust
scripts/init-package.sh my-package
```

The script rewrites the crate name, library name, repository name, provider, config type, command,
environment prefix, route and view namespaces, asset name, and every reference in the workspace,
tests, docs, and CI. It refuses to run on an already initialized copy. It avoids GNU-only `sed -i`
and Bash 4 case conversion, so the Bash 3.2 and BSD `sed` shipped by macOS work as well as Linux.

The self-reference defaults to the crate name with a trailing `-laravel` removed. Pass a second
argument to choose it explicitly:

```sh
scripts/init-package.sh acme-laravel acme
```

After that:

1. Review `Cargo.toml` (`description`, `repository`, `keywords`, `include`).
2. Replace the sample config, command, service, model, migration, routes, view, and asset.
3. Add host tables under `tests/database/migrations/`.
4. Register anything else the package needs in `src/provider.rs`.
5. Set `version`, `repository`, `description`, and `include` for the new package.
6. Decide whether the new package is published or template-only. See
   [`docs/releasing.md`](docs/releasing.md).
7. Run `just test`, `just test-pg`, `just test-mysql`, `just test-template`, and `just lint`.

## Publishing

```sh
just package        # cargo package --list
just publish-dry-run
cargo publish -p everything-laravel --features sqlite
```

The crate has no default database driver, so publish verification must enable one. Use
`--features sqlite` (or `postgres`/`mysql`) when running `cargo publish`; docs.rs enables `sqlite`
through the package metadata. Pushing a `v*` tag creates a GitHub release; setting the repository
variable `PUBLISH_CRATE` to `true` also publishes the crate from the release workflow. See
[`docs/releasing.md`](docs/releasing.md) before tagging.

Keep `Cargo.lock` committed. When publishing, verify that migrations, views, assets, and
documentation are in the archive and that `target/`, `.env`, and `playground/` are not.

The dependency uses `laravel-rust = "0.1.6"` (a caret requirement), not `=0.1.6`, so applications
on later compatible `0.1.x` releases can install the package. Bump the floor deliberately after
testing against it.

## Contributing

Read [`CONTRIBUTING.md`](CONTRIBUTING.md) before opening a pull request. Report vulnerabilities
privately through [`SECURITY.md`](SECURITY.md); all participants follow the
[`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md). Release and versioning details are in
[`docs/releasing.md`](docs/releasing.md).

## Design notes

- The package depends on `laravel-rust` with `default-features = false` so installing it never
  forces Inertia, MiniJinja, or a database driver on an application.
- The `sqlite`, `postgres`, and `mysql` features exist only so the crate can build on its own for
  `cargo publish` and docs.rs. Applications use their own driver feature. Publish verification
  therefore needs one of them enabled explicitly.
- The provider registers migrations, commands, routes, views, assets, the schedule, and error
  handling. `build.rs` watches the embedded directories so new files trigger a rebuild.
- Do not add a `rust-toolchain.toml` that pins an old toolchain unless you want every contributor
  to use it. `rust-version = "1.99"` plus the CI MSRV job is enough.
