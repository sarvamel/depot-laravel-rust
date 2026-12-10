use serde::{Serialize, de::DeserializeOwned};

use crate::error::Result;

use super::Collection;
use super::blocking::blocking;

impl<T> Collection<T>
where
    T: Serialize + DeserializeOwned + Send + Sync + 'static,
{
    /// Lists the ids in this collection.
    ///
    /// # Errors
    ///
    /// Returns an error for a bad collection name or an unreadable record name.
    pub async fn ids(&self) -> Result<Vec<String>> {
        let name = self.name.clone();
        let depot = self.depot.clone();

        blocking(move || depot.ids(&name)).await
    }
}
