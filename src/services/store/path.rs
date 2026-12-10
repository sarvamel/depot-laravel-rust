use std::path::Path;

use super::Depot;

impl Depot {
    /// Returns the store root.
    pub fn path(&self) -> &Path {
        &self.root
    }
}
