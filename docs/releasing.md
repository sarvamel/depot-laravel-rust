# Releasing

## Before tagging

1. Choose the next semantic version. While the crate is `0.x`, a breaking change bumps the minor
   version.
2. Update `version` in `Cargo.toml` and add a `CHANGELOG.md` entry with the date.
3. Keep the `laravel-rust` requirement aligned with the version the package is tested against.
   The crate uses `default-features = false`; do not add database, Inertia, or MiniJinja features.
4. Run the full checks:

   ```sh
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace --all-targets
   cargo test -p depot-laravel --doc
   RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p depot-laravel
   cargo publish -p depot-laravel --dry-run
   ```

   `just ci` runs the same commands.

5. Inspect `cargo package -p depot-laravel --list`. The archive contains `src/`, `docs/`,
   `README.md`, `LICENSE.md`, and `CHANGELOG.md`. It must not contain `target/`, `.env`, or
   `playground/`.

6. Commit the version and changelog changes.

## Tagging and automation

`.github/workflows/release.yml` runs when a `v*` tag is pushed. It checks that the tag matches the
`Cargo.toml` version, runs the tests and docs, creates a GitHub release, and optionally publishes to
crates.io.

To enable crates.io publishing:

1. Add a repository secret named `CARGO_REGISTRY_TOKEN` with a token that can publish the crate.
2. Add a repository variable named `PUBLISH_CRATE` with the value `true`.

Without the variable, the workflow still creates the GitHub release and never uploads to crates.io.

```sh
git tag v0.1.0
git push origin v0.1.0
```

A manual `cargo publish -p depot-laravel` works too. No feature flags are needed: the crate has no
optional database driver.

## After publishing

- Check the crates.io page and the docs.rs build.
- Verify the install snippet in a clean application, including `depot:init`.
- Keep `CHANGELOG.md` and the Git tag in sync.

## Versioning notes

- `Cargo.lock` stays committed so the workspace resolves reproducibly.
- The playground is `publish = false` and is not part of the crate archive.
- Do not tag a version that has not passed the dry run; crates.io versions cannot be replaced.
