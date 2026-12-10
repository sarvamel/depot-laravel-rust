use std::path::Path;

use super::keyring_path::keyring_path;

/// Returns whether a keyring exists for a store root.
pub(crate) fn exists(root: &Path) -> bool {
    keyring_path(root).is_file()
}
