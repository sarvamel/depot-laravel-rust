use std::{path::PathBuf, sync::Arc};

use crate::error::Result;
use crate::services::keyring;
use crate::support::mem;

use super::Depot;

impl Depot {
    /// Creates a new store and seals a master key with `passphrase`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::AlreadyInitialized`](crate::Error::AlreadyInitialized) when a keyring already exists, or
    /// an error when the keyring cannot be written.
    pub fn create(root: impl Into<PathBuf>, passphrase: &str) -> Result<Self> {
        let root = root.into();
        let keys = keyring::create(&root, passphrase)?;

        mem::harden_process();

        Ok(Self {
            root,
            keys: Arc::new(keys),
        })
    }
}
