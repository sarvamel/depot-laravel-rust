# Contributing

Thanks for helping improve the template. The repository is both a working package and the
environment used to develop it, so changes should keep both paths healthy.

## Setup

```sh
just db-up       # PostgreSQL, MySQL, and Redis; optional for the SQLite suite
just setup       # creates playground/.env and a fresh APP_KEY
just migrate
```

If you do not use `just`, run the commands from the `justfile` directly.

## Checks

Run the pull-request checks before opening a pull request:

```sh
just lint
just test
just test-playground
just docs
just publish-dry-run
```

With Docker available, also run:

```sh
just test-pg
just test-mysql
just test-template
```

`just test-template` copies the repository, runs `scripts/init-package.sh acme-laravel acme`, and
tests the renamed crate. Run it whenever you change the script, the provider, names, paths, embedded
files, or CI references.

## Guidelines

- Keep the sample small and focused. It exists to demonstrate package wiring, not to become a
  framework.
- Preserve the three-name convention: repository, crate, and self-reference. Update
  `scripts/init-package.sh` and its test when you add a name-bearing file or reference.
- Add or update an integration test for behavior changes. Tests run against SQLite by default and
  must also pass with `--features postgres` and `--features mysql`.
- Keep `missing_docs` and the workspace lints clean. Public items need documentation.
- Update `README.md`, `docs/`, and `CHANGELOG.md` when behavior, commands, or the public API change.
- Do not commit `playground/.env`, database volumes, or `target/`.
- Do not add a `rust-toolchain.toml` that pins an older toolchain. The MSRV is declared in
  `Cargo.toml` and checked by CI.

## Pull requests

Describe the problem, the change, and how you verified it. Include the database engines you tested
and whether you ran `just test-template`. Small, focused pull requests are easiest to review.

By participating, you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
