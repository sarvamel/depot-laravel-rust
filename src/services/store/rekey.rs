use std::path::PathBuf;

use crate::error::Result;
use crate::services::keyring;

use super::Depot;

impl Depot {
    /// Re-wraps the master key with a new passphrase.
    ///
    /// Records are not re-encrypted; only the keyring file changes.
    ///
    /// # Errors
    ///
    /// Returns [`Error::WrongPassphrase`](crate::Error::WrongPassphrase) when the old passphrase does not open
    /// the keyring, or an error when the keyring cannot be written.
    pub fn rekey(root: impl Into<PathBuf>, old_passphrase: &str, new_passphrase: &str) -> Result<()> {
        keyring::rewrap(&root.into(), old_passphrase, new_passphrase)
    }
}
