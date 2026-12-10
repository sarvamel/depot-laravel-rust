# depot

<p align="center">
  <img src="assets/logo.svg" alt="depot" width="420">
</p>

An encrypted, flat-file record store for [Laravel for Rust](https://github.com/laravel/rust-framework).
It keeps one encrypted file per record and needs no database driver.

`depot` targets `laravel-rust` 0.2.0. The crate depends on it with
`default-features = false`; it brings neither a database driver nor the Inertia or MiniJinja
integrations.

## What it does

- Stores typed values with `Collection<T>`: `put`, `get`, `delete`, `contains`, `ids`, `all`,
  and a Rust closure `filter`.
- Encrypts values with X25519, HKDF-SHA256, and ChaCha20-Poly1305.
- Encrypts record names with AES-256-SIV, so the same key always maps to the same file and no
  lookup index is needed.
- Keeps a keyring sealed by an operator passphrase: Argon2id derives a key-encryption key, which
  wraps a random master key.
- Locks writes per shard, writes through a temporary file, and renames atomically.
- Ships `depot:init`, `depot:rekey`, and `depot:verify` commands, and a service provider that reads
  `DEPOT_PATH` and `DEPOT_PASSPHRASE`.

## Install

```toml
[dependencies]
depot-laravel = "0.2"
laravel-rust = { version = "0.2.0", default-features = false }
```

Register the provider:

```rust
use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(depot_laravel::DepotServiceProvider);
    });
```

Set the store location and the startup passphrase:

```dotenv
DEPOT_PATH=storage/app/database/depot
DEPOT_PASSPHRASE=a long passphrase
```

`DEPOT_PATH` is optional; it defaults to `storage/app/database/depot` under `APP_BASE_PATH`.

Create the keyring once:

```sh
cargo run -- depot:init
```

The command prompts twice unless `--passphrase-env NAME` supplies the passphrase. It refuses to
overwrite an existing keyring.

## Use

```rust
use depot_laravel::Depot;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct User {
    name: String,
    active: bool,
}

let depot = Depot::open_with_passphrase("storage/app/database/depot", "a long passphrase")?;
let users = depot.collection::<User>("users");

users.put("01j9abc", &User { name: "Kucing".into(), active: true }).await?;

let user = users.get("01j9abc").await?;
let active = users.filter(|user| user.active).await?;

users.delete("01j9abc").await?;
```

Collection names and record ids are one lowercase segment each: ASCII letters, digits, `_`, and
`-`, up to 64 bytes. The canonical key is `collection/id`. A value is JSON-encoded before
encryption and may be up to 16 MiB.

## Commands

| Command | Purpose |
|---------|---------|
| `depot:init` | Create the keyring and print the store path. |
| `depot:rekey` | Re-wrap the master key with a new passphrase; records are not re-encrypted. |
| `depot:verify` | Authenticate every record name and value, and report unreadable files. |

All three accept `--path`. The passphrase options exist for deployment scripts; prompts are the
default.

## Storage layout

```text
storage/app/database/depot/
  .depot/
    keyring.json        # salt, Argon2id parameters, key id, wrapped master key (0600)
    locks/<shard>.lock  # one advisory lock per shard
  q3/
    9f2c...zP.enc       # one encrypted record
  w8/
    1a4b...Qm.enc
```

The file name is `base64url(AES-SIV(canonical key)) + ".enc"`. The first two characters name the
shard directory. Record files and the keyring are created with mode `0600`; shard, lock, and
`.depot` directories use `0700` on Unix.

## Cryptography

1. The passphrase is stretched with Argon2id (19 MiB, two passes, one lane by default).
2. The derived key-encryption key wraps a random 32-byte master key with ChaCha20-Poly1305. The
   keyring stores only the wrapped key.
3. HKDF-SHA256 derives two subkeys from the master: a 64-byte AES-SIV key for names and a 32-byte
   X25519 seed for contents.
4. Each record gets a fresh ephemeral X25519 key pair. The shared secret goes through HKDF-SHA256
   to a one-use ChaCha20-Poly1305 key. The associated data binds the content context label
   (`depot-record-v1`), the key id, and the canonical key, so moving a record to another key or
   context fails authentication.
5. Secret byte arrays are zeroized on drop. On Linux the process marks itself non-dumpable, and
   key memory is `mlock`ed when the process is allowed to lock it.

Key comparison and decryption failures are reported as errors; there is no plaintext fallback.

## Security limits

These are part of the design, not implementation gaps:

- The passphrase and master key live in the application process. A compromised host, a root user,
  a debugger, or an RCE can read them. Encryption protects data at rest (disks, backups, stolen
  files), not a running host. A future `KeyProvider` can fetch the key from a KMS, an HSM, or a
  separate reader process.
- File count, file size, modification times, and access patterns are visible. Record names and
  contents are not.
- `filter` decrypts every record in the collection; there is no secondary index.
- `depot:rekey` changes the keyring only. Rotating `key_id` and re-encrypting every record is not
  implemented.
- One keyring per store. There is no per-collection key or multi-user access control.
- `mlock`, process-wide dump exclusion, and the non-root recommendation are best-effort
  mitigations, not a guarantee.
- `verify` authenticates names and ciphertexts. It cannot validate the JSON shape expected by a
  concrete `T`.

## Using another key source

The store takes any `KeyProvider`:

```rust
use std::path::Path;
use zeroize::Zeroizing;
use depot_laravel::{Depot, KeyProvider};

struct KmsProvider;

impl KeyProvider for KmsProvider {
    fn master_key(&self, _keyring_path: &Path) -> depot_laravel::Result<Zeroizing<[u8; 32]>> {
        // Fetch and unwrap the master key from the KMS.
        # todo!()
    }
}

let depot = Depot::open("storage/app/database/depot", &KmsProvider)?;
```

Register the instance after the provider to replace the passphrase-backed singleton:

```rust
.with_services(|services| {
    services.instance(Depot::open(path, &KmsProvider).expect("open depot"));
})
```

## Development

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
cargo test -p depot-laravel --doc
cargo doc --no-deps -p depot-laravel
cargo publish -p depot-laravel --dry-run
```

`just` wraps the same checks. The playground has no database; it uses a file session driver and a
temporary depot store under the system temporary directory.

## License

MIT. See [LICENSE.md](LICENSE.md).
