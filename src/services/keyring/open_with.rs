use std::path::Path;

use crate::error::{Error, Result};
use crate::services::key_provider::KeyProvider;

use super::Keys;
use super::keyring_path::keyring_path;
use super::load::load;

/// Opens an existing keyring with a key provider.
pub(crate) fn open_with(root: &Path, provider: &dyn KeyProvider) -> Result<Keys> {
    let path = keyring_path(root);

    if !path.is_file() {
        return Err(Error::NotInitialized(root.to_path_buf()));
    }

    let file = load(&path)?;
    let master = provider.master_key(&path)?;

    Keys::derive(master, file.key_id)
}
