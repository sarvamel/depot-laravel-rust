//! The flat, encrypted record store.

use std::{fmt, path::PathBuf, sync::Arc};

use crate::services::keyring::Keys;

mod all;
mod collection;
mod collection_records;
mod create;
mod decrypt;
mod delete;
mod exists;
mod get_bytes;
mod ids;
mod key_id;
mod open;
mod open_with_passphrase;
mod path;
mod path_for;
mod put_bytes;
mod record_file_name;
mod rekey;
mod scan;
mod shard_of;
mod verify;
mod verify_report;
mod with_lock;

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

impl fmt::Debug for Depot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Depot")
            .field("root", &self.root)
            .field("key_id", &self.keys.key_id())
            .finish()
    }
}

pub use verify_report::VerifyReport;
