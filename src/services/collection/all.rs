use serde::{Serialize, de::DeserializeOwned};

use crate::error::Result;

use super::Collection;
use super::blocking::blocking;

impl<T> Collection<T>
where
    T: Serialize + DeserializeOwned + Send + Sync + 'static,
{
    /// Returns every record in the collection with its id.
    ///
    /// # Errors
    ///
    /// Returns an error when any record cannot be read or deserialized.
    pub async fn all(&self) -> Result<Vec<(String, T)>> {
        let name = self.name.clone();
        let depot = self.depot.clone();

        blocking(move || depot.all(&name)).await
    }
}
