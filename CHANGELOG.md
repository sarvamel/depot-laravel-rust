# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.1 - 2026-12-07

### Changed

- Fix `Cargo.lock` package version for the release and publish the logo/packaging updates.

## 0.1.0 - 2026-12-07

### Added

- The `everything` logo (wordmark, lockup, mark, and app icon) and a README logo block.

- A singleton greeting service resolved through the container, with a route that uses it.
- A namespaced view, a package stylesheet served from `/vendor/everything/`, and a `vendor_asset`
  example.
- A scheduled `everything:greet` task, a command option (`--name`), and a typed `EmptyName` error
  backed by `thiserror` and `#[derive(Status)]`.
- An `ExampleRecord` model, an `ExampleRecordFactory`, and integration tests that create and count
  records through the model layer.
- Query-string extraction through `#[laravel::query]`.
- SQLite, PostgreSQL, and MySQL test jobs, a playground smoke-test job, a template-initialization
  job, a rustdoc job with warnings denied, and a publish dry-run in CI.
- `just test-playground`, `just test-mysql`, `just test-template`, `just docs`, `just
  publish-dry-run`, `just ci`, and `just ci-full` recipes.
- A release workflow, issue and pull-request templates, and contributing, security, and conduct
  guides.
- Documentation for the template-versus-published-crate decision and the release process.

### Changed

- Updated `laravel-rust` from `0.1.5` to `0.1.6` (this also updates `multer` to `4.0.0-rc.1`).
- Fixed `just setup` to run the playground's `key:generate` command instead of looking for a
  globally installed Laravel binary.
- Made `scripts/init-package.sh` portable across GNU and BSD/macOS `sed` and Bash versions, and
  extended it to rename the route, view, asset, and stylesheet names.
- Added workspace lints, crate-level documentation, and a runnable doctest.
- Expanded the README and usage documentation around the new template features.

### Removed

- Nothing. The published-crate path remains available; template users can opt out as described in
  `docs/releasing.md`.
