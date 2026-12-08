# Usage

## Open a store

The provider opens the store for the application. Code asks the container for `Depot`:

```rust
use laravel::container::Inject;
use depot_laravel::Depot;

pub async fn report(depot: Inject<Depot>) -> laravel::Result<()> {
    let users = depot.collection::<User>("users");
    let count = users.count().await?;

    println!("{count} users");

    Ok(())
}
```

Outside the container, open the store directly:

```rust
let depot = Depot::open_with_passphrase(path, passphrase)?;
```

`create` initializes a new store. `open` and `open_with_passphrase` open an existing one. All three
are synchronous; the passphrase derivation runs Argon2id.

## Collections

```rust
let users = depot.collection::<User>("users");

users.put("01j9abc", &user).await?;          // insert or replace
let user = users.get("01j9abc").await?;      // Option<User>
let exists = users.contains("01j9abc").await?;
let deleted = users.delete("01j9abc").await?; // bool
let ids = users.ids().await?;
let all = users.all().await?;                 // Vec<(String, User)>
let active = users.filter(|user| user.active).await?;
```

`T` must implement `Serialize`, `DeserializeOwned`, `Send`, `Sync`, and `'static`. Values are JSON,
so field names and enum representations follow serde.

Collection names and ids are one segment each. A segment is 1 to 64 bytes of lowercase ASCII
letters, digits, `_`, or `-`. Uppercase, `/`, `.`, spaces, and control bytes are rejected. The
canonical key is `collection/id`.

`contains` is a file existence check. It does not authenticate the record; use `get` for that.

`filter` runs after every record in the collection is decrypted. It is a full scan, not an index.

## Commands

### `depot:init`

Creates `.depot/keyring.json` and the store directory. Prompts twice for the passphrase. Use
`--passphrase-env NAME` for automation. Fails when a keyring already exists.

### `depot:rekey`

Re-wraps the master key with a new passphrase. Accepts `--passphrase-env` for the current
passphrase and `--new-passphrase-env` for the new one. Records are not touched, so the command is
fast even for a large store. The key id does not change.

### `depot:verify`

Decrypts every record name and value and reports files that fail. Exit status is non-zero when any
record is unreadable. It accepts `--passphrase-env`.

All commands accept `--path` to operate on a store other than the configured one.

## Configuration and dependency injection

`DepotConfig` has two fields:

| Field | Variable | Default |
|-------|----------|---------|
| `path` | `DEPOT_PATH` | `storage/app/database/depot` |
| `passphrase` | `DEPOT_PASSPHRASE` | none |

Override them in the application when a secret store supplies the value:

```rust
.with_config(|config, _| {
    config.section_mut::<DepotConfig>().path = Some("/srv/depot".into());
})
```

The `Depot` singleton is registered with a container factory. To use a different key source,
register an instance after the provider:

```rust
.with_services(|services| {
    services.instance(Depot::open(path, &kms).expect("open depot"));
})
```

A later registration of the same type replaces the provider's singleton.

## File layout

```text
<root>/
  .depot/
    keyring.json
    locks/<shard>.lock
  <shard>/<encrypted-name>.enc
```

The shard is the first two characters of the base64url name. The store is flat: there are no
directories per collection or per key.

## Backup and restore

Stop writers, or snapshot the whole store directory consistently. Copy `.depot/` together with the
shard directories; the keyring is required to read the records. Restoring the keyring from a
different store makes every record unreadable.

The keyring contains no plaintext master key, but it is still sensitive: anyone with the keyring
and the passphrase can read the store.

## Deletion

`delete` removes the file. Filesystems and SSDs may retain old blocks, and backups may contain the
record. The ciphertext remains useless without the keyring and passphrase, but deletion is not a
secure erase.

## Errors

Operations return `depot_laravel::Error`:

| Variant | Meaning |
|---------|---------|
| `InvalidKey` | The collection or id is not one valid segment. |
| `RecordTooLarge` | The JSON value exceeds 16 MiB. |
| `NotInitialized` / `AlreadyInitialized` | The keyring is missing or already present. |
| `WrongPassphrase` | The keyring did not unwrap. |
| `Record` | A name or ciphertext failed authentication, or JSON did not deserialize. |
| `Json` | A value could not be serialized to JSON before writing. |
| `Io` | A filesystem operation failed, with the path. |
| `Keyring` / `Crypto` | The keyring file or a cryptographic operation is malformed or failed. |
| `MissingPassphrase` / `PassphraseMismatch` | A command could not read a passphrase, or the two prompts differ. |
| `Task` | The blocking storage task could not run (for example, no Tokio runtime). |
| `VerificationFailed` | `depot:verify` found unreadable records. |

A record error is never silently skipped by `ids`, `all`, or `filter`; those operations fail so a
caller does not mistake a damaged collection for a smaller one. `verify` is the operation that
collects per-file failures.

## Concurrency

Writes lock the shard file under `.depot/locks/`. The lock is advisory and process-scoped by the
operating system; every writer must use this crate. Readers do not lock and see either the old or
the new record because writes rename atomically.

Two writers to the same key are serialized; the last write wins. Back up the store before running
multiple application instances against a network filesystem; advisory locks are reliable on a
local filesystem, not on every network filesystem.
