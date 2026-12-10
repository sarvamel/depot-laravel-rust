use fs2::FileExt as _;

use crate::error::{Error, Result};
use crate::support::fsutil;

use super::Depot;

impl Depot {
    pub(super) fn with_lock<T>(&self, shard: &str, operation: impl FnOnce() -> Result<T>) -> Result<T> {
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
