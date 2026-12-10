use serde::{Serialize, de::DeserializeOwned};

use crate::error::{Error, Result};

use super::Collection;
use super::blocking::blocking;
use super::canonical::canonical;

impl<T> Collection<T>
where
    T: Serialize + DeserializeOwned + Send + Sync + 'static,
{
    /// Returns the record under `id`, or `None` when it does not exist.
    ///
    /// # Errors
    ///
    /// Returns an error for a bad key, an unreadable file, or a value that does
    /// not deserialize.
    pub async fn get(&self, id: &str) -> Result<Option<T>> {
        let key = canonical(&self.name, id)?;
        let depot = self.depot.clone();
        let bytes = blocking(move || depot.get_bytes(&key)).await?;

        bytes.map(|bytes| deserialize(id, &bytes)).transpose()
    }
}

fn deserialize<T: DeserializeOwned>(id: &str, bytes: &[u8]) -> Result<T> {
    serde_json::from_slice(bytes)
        .map_err(|error| Error::Record(format!("the record {id:?} is not valid JSON: {error}")))
}
