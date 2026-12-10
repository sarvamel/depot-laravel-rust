use std::{fs, path::Path};

use crate::error::{IoContext, Result};

use super::set_private_dir::set_private_dir;

/// Creates a directory tree without changing the permissions of existing paths.
pub(crate) fn ensure_dir(path: &Path) -> Result<()> {
    let existed = path.exists();

    fs::create_dir_all(path).at(path)?;

    if !existed {
        set_private_dir(path)?;
    }

    Ok(())
}
