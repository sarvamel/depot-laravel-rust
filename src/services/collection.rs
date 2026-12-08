//! Typed collections over a depot store.

use std::{fmt, marker::PhantomData};

use serde::{Serialize, de::DeserializeOwned};

use crate::error::{Error, Result};
use crate::services::key;
use crate::services::store::{Depot, deserialize, serialize};

/// A typed view of records that share a collection name.
///
/// The collection name is one lowercase segment. Record ids are one segment
/// too, so `users/01j9abc` is the canonical key of `users.put("01j9abc", ..)`.
pub struct Collection<T> {
    depot: Depot,
    name: String,
    marker: PhantomData<fn() -> T>,
}

impl<T> Collection<T> {
    pub(crate) fn new(depot: Depot, name: &str) -> Self {
        Self {
            depot,
            name: name.to_owned(),
            marker: PhantomData,
        }
    }

    /// Returns the collection name.
    pub fn name(&self) -> &str {
        &self.name
    }

    fn canonical(&self, id: &str) -> Result<String> {
        key::validate_segment(&self.name)?;
        key::validate_segment(id)?;

        Ok(format!("{}/{}", self.name, id))
    }
}

impl<T> Clone for Collection<T> {
    fn clone(&self) -> Self {
        Self {
            depot: self.depot.clone(),
            name: self.name.clone(),
            marker: PhantomData,
        }
    }
}

impl<T> fmt::Debug for Collection<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Collection")
            .field("name", &self.name)
            .field("depot", &self.depot)
            .finish()
    }
}

impl<T> Collection<T>
where
    T: Serialize + DeserializeOwned + Send + Sync + 'static,
{
    /// Stores a value under `id`, replacing an existing record.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidKey`] for a bad collection or id, or
    /// [`Error::RecordTooLarge`] when the encoded value exceeds
    /// [`MAX_RECORD_BYTES`](crate::MAX_RECORD_BYTES).
    pub async fn put(&self, id: &str, value: &T) -> Result<()> {
        let canonical = self.canonical(id)?;
        let bytes = serialize(value)?;
        let depot = self.depot.clone();

        blocking(move || depot.put_bytes(&canonical, &bytes)).await
    }

    /// Returns the record under `id`, or `None` when it does not exist.
    ///
    /// # Errors
    ///
    /// Returns an error for a bad key, an unreadable file, or a value that does
    /// not deserialize.
    pub async fn get(&self, id: &str) -> Result<Option<T>> {
        let canonical = self.canonical(id)?;
        let depot = self.depot.clone();
        let bytes = blocking(move || depot.get_bytes(&canonical)).await?;

        bytes.map(|bytes| deserialize(id, &bytes)).transpose()
    }

    /// Deletes the record under `id`, returning whether it existed.
    ///
    /// # Errors
    ///
    /// Returns an error for a bad key or a filesystem failure.
    pub async fn delete(&self, id: &str) -> Result<bool> {
        let canonical = self.canonical(id)?;
        let depot = self.depot.clone();

        blocking(move || depot.delete(&canonical)).await
    }

    /// Returns whether a record file exists under `id`.
    ///
    /// Existence is a cheap file check; use [`get`](Self::get) to authenticate
    /// the record.
    ///
    /// # Errors
    ///
    /// Returns an error for a bad key or a filesystem failure.
    pub async fn contains(&self, id: &str) -> Result<bool> {
        let canonical = self.canonical(id)?;
        let depot = self.depot.clone();

        blocking(move || depot.exists(&canonical)).await
    }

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

    /// Returns the number of records in the collection.
    ///
    /// # Errors
    ///
    /// Returns an error when the collection cannot be scanned.
    pub async fn count(&self) -> Result<usize> {
        Ok(self.ids().await?.len())
    }
}

async fn blocking<T: Send + 'static>(operation: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tokio::task::spawn_blocking(operation)
        .await
        .map_err(|error| Error::Task(error.to_string()))?
}
