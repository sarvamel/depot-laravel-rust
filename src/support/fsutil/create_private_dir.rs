use std::fs;

use std::path::Path;

use crate::error::{IoContext, Result};

use super::set_private_dir::set_private_dir;

/// Creates a directory and sets its permissions to the owner only.
///
/// An existing directory keeps its permissions on the parent paths. The final
/// directory is restricted on every call because it holds keys, locks, or
/// records.
pub(crate) fn create_private_dir(path: &Path) -> Result<()> {
    fs::create_dir_all(path).at(path)?;
    set_private_dir(path)
}
