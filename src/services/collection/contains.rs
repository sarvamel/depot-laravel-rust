use serde::{Serialize, de::DeserializeOwned};

use crate::error::Result;

use super::Collection;
use super::blocking::blocking;
use super::canonical::canonical;

impl<T> Collection<T>
where
    T: Serialize + DeserializeOwned + Send + Sync + 'static,
{
    /// Returns whether a record file exists under `id`.
    ///
    /// Existence is a cheap file check; use [`get`](Self::get) to authenticate
    /// the record.
    ///
    /// # Errors
    ///
    /// Returns an error for a bad key or a filesystem failure.
    pub async fn contains(&self, id: &str) -> Result<bool> {
        let key = canonical(&self.name, id)?;
        let depot = self.depot.clone();

        blocking(move || depot.exists(&key)).await
    }
}
