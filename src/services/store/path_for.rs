use std::path::PathBuf;

use crate::error::Result;
use crate::services::key;

use super::{Depot, record_file_name::record_file_name, shard_of::shard_of};

impl Depot {
    pub(super) fn path_for(&self, canonical: &str) -> Result<PathBuf> {
        let name = key::name_for(self.keys.siv(), canonical)?;
        let shard = shard_of(&name)?;

        Ok(self.root.join(shard).join(record_file_name(&name)))
    }
}
