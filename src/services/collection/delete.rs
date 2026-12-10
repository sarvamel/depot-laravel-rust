use serde::{Serialize, de::DeserializeOwned};

use crate::error::Result;

use super::Collection;
use super::blocking::blocking;
use super::canonical::canonical;

impl<T> Collection<T>
where
    T: Serialize + DeserializeOwned + Send + Sync + 'static,
{
    /// Deletes the record under `id`, returning whether it existed.
    ///
    /// # Errors
    ///
    /// Returns an error for a bad key or a filesystem failure.
    pub async fn delete(&self, id: &str) -> Result<bool> {
        let key = canonical(&self.name, id)?;
        let depot = self.depot.clone();

        blocking(move || depot.delete(&key)).await
    }
}
