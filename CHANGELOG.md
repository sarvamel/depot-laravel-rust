# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.2.8 - 2026-12-15

### Changed

- Bump crate and internal dependency versions for release consistency.

## 0.2.1 - 2026-12-10

### Changed

- Hardened keyring initialization flow: exclusive lock during init, safer write behavior, and atomic replacement for keyring writes.
- Clarified record-envelope associated data documentation (AAD binds `depot-record-v1`, key id, and canonical key).
- Updated documentation/install snippets to reference `depot-laravel = "0.2"` examples aligned with the 0.2 line.

## 0.2.0 - 2026-12-09

### Changed

- Upgraded major crypto dependencies: `aes-siv` to `0.8` and `chacha20poly1305` to `0.11`, with API migrations in `src/services/envelope.rs`, `src/services/key.rs`, and `src/services/keyring.rs`.
- Applied `cargo fmt` and fixed Clippy warnings related to the crypto API migration.

## 0.1.0 - 2026-12-08

### Added

- Encrypted flat-file storage with one file per record, sharded by the first two
  characters of the encrypted name.
- `Collection<T>` with `put`, `get`, `delete`, `contains`, `ids`, `all`, `count`,
  and a Rust closure `filter`.
- X25519 + HKDF-SHA256 + ChaCha20-Poly1305 content encryption, with the canonical
  key bound as associated data.
- Deterministic AES-256-SIV record names and a separate name key.
- Passphrase keyring: Argon2id-derived key-encryption key wrapping a random master
  key, with zeroizing memory, best-effort `mlock`, and process-wide dump exclusion.
- `KeyProvider` trait and `PassphraseKeyProvider`.
- Per-shard advisory write locks, temporary-file writes, `fsync`, and atomic
  rename.
- `depot:init`, `depot:rekey`, and `depot:verify` commands.
- `DepotServiceProvider` configuration discovery, `Depot` singleton, and
  `DEPOT_PATH` / `DEPOT_PASSPHRASE` support.
- A playground without a database.
- Integration tests for round-trips, deterministic names, tampering, key binding,
  wrong passphrases, rekeying, permissions, concurrency, and verification.

### Removed

- The template's database features, migrations, model, factory, routes, views,
  assets, schedule, Docker services, and database CI jobs.
