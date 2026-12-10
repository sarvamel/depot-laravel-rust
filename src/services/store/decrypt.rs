use std::path::Path;

use crate::error::{Error, Result};
use crate::services::envelope;

use super::Depot;

impl Depot {
    pub(super) fn decrypt(&self, path: &Path, canonical: &str, bytes: &[u8]) -> Result<Vec<u8>> {
        envelope::open(&self.keys, canonical, bytes)
            .map_err(|error| Error::Record(format!("{}: {error}", path.display())))
    }
}
