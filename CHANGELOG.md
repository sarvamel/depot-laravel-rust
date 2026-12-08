# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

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
