use super::Depot;

impl Depot {
    /// Returns the key id recorded in the keyring.
    pub fn key_id(&self) -> u16 {
        self.keys.key_id()
    }
}
