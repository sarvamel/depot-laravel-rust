use crate::error::{Error, Result};
use crate::services::{envelope, key};
use crate::support::fsutil;

use super::{Depot, MAX_RECORD_BYTES, record_file_name::record_file_name, shard_of::shard_of};

impl Depot {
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
}
