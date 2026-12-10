use std::{fs::File, path::Path};

/// Flushes a directory entry so a rename or removal survives a crash.
pub(crate) fn sync_directory(path: &Path) {
    #[cfg(unix)]
    {
        if let Ok(directory) = File::open(path) {
            let _ = directory.sync_all();
        }
    }

    #[cfg(not(unix))]
    {
        let _ = path;
    }
}
