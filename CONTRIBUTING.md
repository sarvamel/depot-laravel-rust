# Contributing

## Setup

```sh
cargo test --workspace --all-targets
```

No database or Docker service is required. The playground writes its test store under the system
temporary directory.

## Checks

Run the pull-request checks before opening a pull request:

```sh
just lint
just test
just docs
just publish-dry-run
```

`just ci` runs all of them.

## Guidelines

- Keep the store small and focused. It is not a query engine.
- Public items need documentation; the workspace enables `missing_docs`.
- Add or update an integration test for behavior changes. Crypto changes need a test for the
  failure case too, not only the happy path.
- Update `README.md`, `docs/`, and `CHANGELOG.md` when behavior, commands, or the public API
  change.
- Do not commit `playground/.env`, store directories, or `target/`.
- Do not add a `rust-toolchain.toml` that pins an older toolchain. The MSRV is declared in
  `Cargo.toml` and checked by CI.
- Never weaken a check to make a change pass. Fix the cause or explain why the check is wrong.

## Security changes

Changes to key derivation, envelope format, name encryption, or file layout need:

- a compatibility note in the changelog;
- a test that an old keyring or record still opens, or a documented migration;
- a review of what the change does to the threat model in the README.

Do not add a fallback that writes plaintext when encryption fails.

## Pull requests

Describe the problem, the change, and how you verified it. Small, focused pull requests are
easiest to review.

By participating, you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
