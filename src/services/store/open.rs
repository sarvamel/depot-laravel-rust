use std::{path::PathBuf, sync::Arc};

use crate::error::{Error, Result};
use crate::services::key_provider::KeyProvider;
use crate::services::keyring;
use crate::support::mem;

use super::Depot;

impl Depot {
    /// Opens an existing store with a key provider.
    ///
    /// # Errors
    ///
    /// Returns [`Error::NotInitialized`](crate::Error::NotInitialized) when the keyring is missing, or an
    /// error when the provider cannot unwrap the master key.
    pub fn open(root: impl Into<PathBuf>, provider: &dyn KeyProvider) -> Result<Self> {
        let root = root.into();

        if !keyring::exists(&root) {
            return Err(Error::NotInitialized(root));
        }

        let keys = keyring::open_with(&root, provider)?;

        mem::harden_process();

        Ok(Self {
            root,
            keys: Arc::new(keys),
        })
    }
}
