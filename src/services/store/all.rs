use serde::de::DeserializeOwned;

use crate::error::{Error, Result};

use super::Depot;

impl Depot {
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
}
