use std::fs;

use crate::error::{Error, Result};
use crate::services::key;
use crate::support::fsutil;

use super::{Depot, record_file_name::record_file_name, shard_of::shard_of};

impl Depot {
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
}
