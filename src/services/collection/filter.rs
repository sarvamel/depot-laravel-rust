use serde::{Serialize, de::DeserializeOwned};

use crate::error::Result;

use super::Collection;

impl<T> Collection<T>
where
    T: Serialize + DeserializeOwned + Send + Sync + 'static,
{
    /// Returns the records that `predicate` accepts.
    ///
    /// The predicate runs in Rust after each record is decrypted, so a filter
    /// scans the collection.
    ///
    /// # Errors
    ///
    /// Returns an error when any record cannot be read or deserialized.
    pub async fn filter<F>(&self, predicate: F) -> Result<Vec<T>>
    where
        F: Fn(&T) -> bool + Send + 'static,
    {
        let records = self.all().await?;

        Ok(records
            .into_iter()
            .filter(|(_, value)| predicate(value))
            .map(|(_, value)| value)
            .collect())
    }
}
