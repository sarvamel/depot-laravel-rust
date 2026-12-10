use crate::error::Result;
use crate::services::key;

use super::Depot;

impl Depot {
    pub(crate) fn exists(&self, canonical: &str) -> Result<bool> {
        key::validate_key(canonical)?;

        Ok(self.path_for(canonical)?.is_file())
    }
}
