//! The flat, encrypted record store.

use std::{
    fmt, fs,
    path::{Path, PathBuf},
    sync::Arc,
};

use fs2::FileExt as _;
use serde::{Serialize, de::DeserializeOwned};

use crate::error::{Error, IoContext, Result};
use crate::services::collection::Collection;
use crate::services::envelope;
use crate::services::key;
use crate::services::key_provider::KeyProvider;
use crate::services::keyring::{self, Keys};
use crate::support::{fsutil, mem};

/// The largest value, in bytes, that one record may hold after JSON encoding.
pub const MAX_RECORD_BYTES: usize = 16 * 1024 * 1024;

/// An open depot store.
///
/// A store keeps one encrypted file per record, under a flat directory with a
/// two-character shard per file. Clones share the same root and keys.
#[derive(Clone)]
pub struct Depot {
    root: PathBuf,
    keys: Arc<Keys>,
}

impl Depot {
    /// Creates a new store and seals a master key with `passphrase`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::AlreadyInitialized`] when a keyring already exists, or
    /// an error when the keyring cannot be written.
    pub fn create(root: impl Into<PathBuf>, passphrase: &str) -> Result<Self> {
        let root = root.into();
        let keys = keyring::create(&root, passphrase)?;

        mem::harden_process();

        Ok(Self {
            root,
            keys: Arc::new(keys),
        })
    }

    /// Opens an existing store with a key provider.
    ///
    /// # Errors
    ///
    /// Returns [`Error::NotInitialized`] when the keyring is missing, or an
    /// error when the provider cannot unwrap the master key.
    pub fn open(root: impl Into<PathBuf>, provider: &dyn KeyProvider) -> Result<Self> {
        let root = root.into();

        if !keyring::exists(&root) {
            return Err(Error::NotInitialized(root));
        }

        let keys = keyring::open_with(&root, provider)?;

        mem::harden_process();

        Ok(Self {
            root,
            keys: Arc::new(keys),
        })
    }

    /// Re-wraps the master key with a new passphrase.
    ///
    /// Records are not re-encrypted; only the keyring file changes.
    ///
    /// # Errors
    ///
    /// Returns [`Error::WrongPassphrase`] when the old passphrase does not open
    /// the keyring, or an error when the keyring cannot be written.
    pub fn rekey(root: impl Into<PathBuf>, old_passphrase: &str, new_passphrase: &str) -> Result<()> {
        keyring::rewrap(&root.into(), old_passphrase, new_passphrase)
    }

    /// Opens an existing store with a passphrase.
    ///
    /// # Errors
    ///
    /// Returns [`Error::WrongPassphrase`] when the passphrase does not open the
    /// keyring, or another error when the keyring cannot be read.
    pub fn open_with_passphrase(root: impl Into<PathBuf>, passphrase: &str) -> Result<Self> {
        Self::open(
            root,
            &crate::services::key_provider::PassphraseKeyProvider::new(passphrase),
        )
    }

    /// Returns the store root.
    pub fn path(&self) -> &Path {
        &self.root
    }

    /// Returns the key id recorded in the keyring.
    pub fn key_id(&self) -> u16 {
        self.keys.key_id()
    }

    /// Returns a typed collection.
    ///
    /// The collection name is validated when an operation runs. It must be one
    /// lowercase segment: letters, digits, `_`, and `-`.
    pub fn collection<T>(&self, name: &str) -> Collection<T> {
        Collection::new(self.clone(), name)
    }

    /// Verifies every record file: the name authenticates, the value decrypts,
    /// and the file sits in the shard its name names.
    ///
    /// # Errors
    ///
    /// Returns an error only when the root cannot be scanned. Unreadable records
    /// are reported in the returned [`VerifyReport`].
    pub fn verify(&self) -> Result<VerifyReport> {
        let mut report = VerifyReport::default();

        for entry in self.scan()? {
            let outcome = entry.canonical.and_then(|canonical| self.read_canonical(&canonical));

            match outcome {
                Ok(()) => report.records += 1,
                Err(error) => {
                    report.unreadable += 1;
                    report.errors.push(format!("{}: {error}", entry.path.display()));
                }
            }
        }

        Ok(report)
    }

    pub(crate) fn put_bytes(&self, canonical: &str, bytes: &[u8]) -> Result<()> {
        key::validate_key(canonical)?;

        if bytes.len() > MAX_RECORD_BYTES {
            return Err(Error::RecordTooLarge {
                size: bytes.len(),
                max: MAX_RECORD_BYTES,
            });
        }

        let name = key::name_for(self.keys.siv(), canonical)?;
        let shard = shard_of(&name)?;
        let directory = self.root.join(shard);
        let path = directory.join(record_file_name(&name));

        self.with_lock(shard, || {
            fsutil::create_private_dir(&directory)?;

            let envelope = envelope::seal(&self.keys, canonical, bytes)?;

            fsutil::write_atomic_replace(&path, &envelope, 0o600)
        })
    }

    pub(crate) fn get_bytes(&self, canonical: &str) -> Result<Option<Vec<u8>>> {
        key::validate_key(canonical)?;

        let path = self.path_for(canonical)?;

        match fs::read(&path) {
            Ok(bytes) => {
                if bytes.len() > envelope::OVERHEAD + MAX_RECORD_BYTES {
                    return Err(Error::RecordTooLarge {
                        size: bytes.len(),
                        max: MAX_RECORD_BYTES,
                    });
                }

                self.decrypt(&path, canonical, &bytes).map(Some)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(source) => Err(Error::Io { path, source }),
        }
    }

    pub(crate) fn delete(&self, canonical: &str) -> Result<bool> {
        key::validate_key(canonical)?;

        let name = key::name_for(self.keys.siv(), canonical)?;
        let shard = shard_of(&name)?;
        let directory = self.root.join(shard);
        let path = directory.join(record_file_name(&name));

        self.with_lock(shard, || match fs::remove_file(&path) {
            Ok(()) => {
                fsutil::sync_directory(&directory);
                Ok(true)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(source) => Err(Error::Io { path, source }),
        })
    }

    pub(crate) fn exists(&self, canonical: &str) -> Result<bool> {
        key::validate_key(canonical)?;

        Ok(self.path_for(canonical)?.is_file())
    }

    pub(crate) fn ids(&self, collection: &str) -> Result<Vec<String>> {
        let mut ids = Vec::new();

        for (id, _) in self.collection_records(collection)? {
            ids.push(id);
        }

        Ok(ids)
    }

    pub(crate) fn all<T>(&self, collection: &str) -> Result<Vec<(String, T)>>
    where
        T: DeserializeOwned,
    {
        let records = self.collection_records(collection)?;
        let mut values = Vec::with_capacity(records.len());

        for (id, canonical) in records {
            let bytes = self
                .get_bytes(&canonical)?
                .ok_or_else(|| Error::Record(format!("the record {canonical:?} disappeared")))?;

            let value = serde_json::from_slice(&bytes)
                .map_err(|error| Error::Record(format!("the record {canonical:?} is not valid JSON: {error}")))?;

            values.push((id, value));
        }

        Ok(values)
    }

    fn collection_records(&self, collection: &str) -> Result<Vec<(String, String)>> {
        key::validate_segment(collection)?;

        let prefix = format!("{collection}/");
        let mut records = Vec::new();

        for entry in self.scan()? {
            let canonical = entry.canonical?;

            let Some(id) = canonical.strip_prefix(&prefix) else {
                continue;
            };

            if id.is_empty() || id.contains('/') {
                return Err(Error::Record(format!(
                    "the record {canonical:?} has an unexpected key depth for collection {collection:?}"
                )));
            }

            records.push((id.to_owned(), canonical));
        }

        Ok(records)
    }

    fn path_for(&self, canonical: &str) -> Result<PathBuf> {
        let name = key::name_for(self.keys.siv(), canonical)?;
        let shard = shard_of(&name)?;

        Ok(self.root.join(shard).join(record_file_name(&name)))
    }

    fn read_canonical(&self, canonical: &str) -> Result<()> {
        let path = self.path_for(canonical)?;
        let bytes = fs::read(&path).at(&path)?;

        self.decrypt(&path, canonical, &bytes).map(|_| ())
    }

    fn decrypt(&self, path: &Path, canonical: &str, bytes: &[u8]) -> Result<Vec<u8>> {
        envelope::open(&self.keys, canonical, bytes)
            .map_err(|error| Error::Record(format!("{}: {error}", path.display())))
    }

    fn scan(&self) -> Result<Vec<ScanEntry>> {
        let mut entries = Vec::new();

        let shards = fs::read_dir(&self.root).at(&self.root)?;

        for shard in shards {
            let shard = shard.at(&self.root)?;
            let shard_path = shard.path();

            if !shard.file_type().at(&shard_path)?.is_dir() {
                continue;
            }

            let shard_name = shard.file_name().to_string_lossy().into_owned();

            if shard_name == ".depot" || shard_name.len() != 2 {
                continue;
            }

            let files = fs::read_dir(&shard_path).at(&shard_path)?;

            for file in files {
                let file = file.at(&shard_path)?;
                let path = file.path();

                if !file.file_type().at(&path)?.is_file() {
                    continue;
                }

                let file_name = file.file_name().to_string_lossy().into_owned();
                let Some(name) = file_name.strip_suffix(".enc") else {
                    continue;
                };

                if !name.starts_with(shard_name.as_str()) {
                    entries.push(ScanEntry {
                        path,
                        canonical: Err(Error::Record(format!(
                            "the record name {name:?} does not match shard {shard_name:?}"
                        ))),
                    });

                    continue;
                }

                entries.push(ScanEntry {
                    path,
                    canonical: key::key_for_name(self.keys.siv(), name),
                });
            }
        }

        entries.sort_by(|left, right| left.path.cmp(&right.path));

        Ok(entries)
    }

    fn with_lock<T>(&self, shard: &str, operation: impl FnOnce() -> Result<T>) -> Result<T> {
        let locks = self.root.join(".depot").join("locks");
        fsutil::create_private_dir(&locks)?;

        let path = locks.join(format!("{shard}.lock"));
        let file = fsutil::open_lock_file(&path)?;

        file.lock_exclusive()
            .map_err(|error| Error::Io { path, source: error })?;

        let result = operation();

        let _ = fs2::FileExt::unlock(&file);

        result
    }
}

impl fmt::Debug for Depot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Depot")
            .field("root", &self.root)
            .field("key_id", &self.keys.key_id())
            .finish()
    }
}

/// The result of [`Depot::verify`].
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct VerifyReport {
    /// The number of records that decrypted.
    pub records: usize,
    /// The number of records that failed.
    pub unreadable: usize,
    /// One message per unreadable record.
    pub errors: Vec<String>,
}

impl VerifyReport {
    /// Returns whether every record decrypted.
    pub fn is_ok(&self) -> bool {
        self.unreadable == 0
    }
}

struct ScanEntry {
    path: PathBuf,
    canonical: Result<String>,
}

fn shard_of(name: &str) -> Result<&str> {
    name.get(..2)
        .ok_or_else(|| Error::Record("the encrypted name is shorter than its shard".into()))
}

fn record_file_name(name: &str) -> String {
    format!("{name}.enc")
}

/// Deserializes one record into the requested type.
pub(crate) fn deserialize<T: DeserializeOwned>(id: &str, bytes: &[u8]) -> Result<T> {
    serde_json::from_slice(bytes)
        .map_err(|error| Error::Record(format!("the record {id:?} is not valid JSON: {error}")))
}

/// Serializes one value for storage.
pub(crate) fn serialize<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    Ok(serde_json::to_vec(value)?)
}
