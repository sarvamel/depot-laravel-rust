use crate::services::collection::Collection;

use super::Depot;

impl Depot {
    /// Returns a typed collection.
    ///
    /// The collection name is validated when an operation runs. It must be one
    /// lowercase segment: letters, digits, `_`, and `-`.
    pub fn collection<T>(&self, name: &str) -> Collection<T> {
        Collection::new(self.clone(), name)
    }
}
