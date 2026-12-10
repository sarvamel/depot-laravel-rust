use crate::error::Result;

use super::Depot;

impl Depot {
    pub(crate) fn ids(&self, collection: &str) -> Result<Vec<String>> {
        let mut ids = Vec::new();

        for (id, _) in self.collection_records(collection)? {
            ids.push(id);
        }

        Ok(ids)
    }
}
