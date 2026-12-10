use std::fs;
use std::path::Path;

use crate::error::{IoContext, Result};

/// Restricts a directory to the owner where the platform supports it.
pub(crate) fn set_private_dir(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).at(path)?;
    }

    Ok(())
}
