use std::{
    fs::{File, OpenOptions},
    path::Path,
};

use crate::error::{IoContext, Result};

/// Opens (and creates when missing) a lock file readable only by the owner.
pub(crate) fn open_lock_file(path: &Path) -> Result<File> {
    let mut options = OpenOptions::new();
    options.create(true).read(true).write(true);

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;

        options.mode(0o600);
    }

    options.open(path).at(path)
}
