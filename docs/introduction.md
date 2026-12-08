# Introduction

`depot` is a Laravel for Rust package that stores typed records in encrypted files. It is meant
for applications that want durable data without running a database: small tools, prototypes,
single-node services, and deployments where the filesystem is the only storage the operator wants
to manage.

The package is not a query engine. A collection is a set of records; listing and filtering scan
and decrypt the collection. That matches small and medium data sets. Large tables, joins, and
indexes belong in a database.

## Design

A record has a canonical key such as `users/01j9abc`. The key is encrypted deterministically with
AES-256-SIV. The base64url form of that ciphertext is the file name, so a lookup computes the
file name instead of searching an index. Record values are JSON, then encrypted with a key derived
from an ephemeral X25519 exchange.

A passphrase protects a keyring rather than every record. Argon2id derives a key-encryption key,
which unwraps a random master key. Changing the passphrase re-wraps the master key and leaves
records untouched.

Writes take an advisory lock per shard, write a temporary file, `fsync`, and rename. Readers see
the old or the new file, not a partial write.

## Names

The repository is `depot-laravel-rust`, the crate is `depot-laravel`, the library is
`depot_laravel`, and commands and environment variables use the `depot` prefix.

## Scope

In scope:

- flat encrypted storage with typed collections and a Rust closure filter;
- passphrase-based key management with a replaceable key provider;
- commands to initialize, rekey, and verify a store;
- honest behavior on corrupt or tampered files: an error, never plaintext.

Out of scope for 0.1:

- a query language, indexes, or joins;
- key rotation that re-encrypts records;
- multi-user access control;
- protection from a compromised host while the store is open.

See the security limits in the [README](../README.md#security-limits).
