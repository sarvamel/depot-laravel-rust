use std::path::{Path, PathBuf};

/// Returns the path of the keyring file for a store root.
pub(crate) fn keyring_path(root: &Path) -> PathBuf {
    root.join(".depot").join("keyring.json")
}
