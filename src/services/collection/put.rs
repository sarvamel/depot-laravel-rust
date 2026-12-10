use serde::{Serialize, de::DeserializeOwned};

use crate::error::Result;

use super::Collection;
use super::blocking::blocking;
use super::canonical::canonical;

impl<T> Collection<T>
where
    T: Serialize + DeserializeOwned + Send + Sync + 'static,
{
    /// Stores a value under `id`, replacing an existing record.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidKey`](crate::Error::InvalidKey) for a bad collection or id, or
    /// [`Error::RecordTooLarge`](crate::Error::RecordTooLarge) when the encoded value exceeds
    /// [`MAX_RECORD_BYTES`](crate::MAX_RECORD_BYTES).
    pub async fn put(&self, id: &str, value: &T) -> Result<()> {
        let key = canonical(&self.name, id)?;
        let bytes = serialize(value)?;
        let depot = self.depot.clone();

        blocking(move || depot.put_bytes(&key, &bytes)).await
    }
}

fn serialize<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    Ok(serde_json::to_vec(value)?)
}
