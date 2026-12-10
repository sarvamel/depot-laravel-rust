use serde::{Serialize, de::DeserializeOwned};

use crate::error::Result;

use super::Collection;

impl<T> Collection<T>
where
    T: Serialize + DeserializeOwned + Send + Sync + 'static,
{
    /// Returns the number of records in the collection.
    ///
    /// # Errors
    ///
    /// Returns an error when the collection cannot be scanned.
    pub async fn count(&self) -> Result<usize> {
        Ok(self.ids().await?.len())
    }
}
