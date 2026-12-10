use super::Collection;

impl<T> Collection<T> {
    /// Returns the collection name.
    pub fn name(&self) -> &str {
        &self.name
    }
}
