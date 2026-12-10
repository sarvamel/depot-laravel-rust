use std::path::PathBuf;

use crate::error::Result;

use super::Depot;

impl Depot {
    /// Opens an existing store with a passphrase.
    ///
    /// # Errors
    ///
    /// Returns [`Error::WrongPassphrase`](crate::Error::WrongPassphrase) when the passphrase does not open the
    /// keyring, or another error when the keyring cannot be read.
    pub fn open_with_passphrase(root: impl Into<PathBuf>, passphrase: &str) -> Result<Self> {
        Self::open(
            root,
            &crate::services::key_provider::PassphraseKeyProvider::new(passphrase),
        )
    }
}
