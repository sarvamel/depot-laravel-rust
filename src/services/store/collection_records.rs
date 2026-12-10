use crate::error::{Error, Result};
use crate::services::key;

use super::Depot;

impl Depot {
    pub(super) fn collection_records(&self, collection: &str) -> Result<Vec<(String, String)>> {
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
}
