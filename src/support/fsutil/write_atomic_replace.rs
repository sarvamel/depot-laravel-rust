use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};

use rand::RngCore;

use crate::error::{Error, IoContext, Result};

use super::sync_directory::sync_directory;

/// Writes bytes atomically by replacing the destination file.
///
/// The temporary file lives in the destination directory so the rename never
/// crosses a filesystem boundary. This overwrites an existing destination.
pub(crate) fn write_atomic_replace(path: &Path, bytes: &[u8], mode: u32) -> Result<()> {
    let parent = path.parent().ok_or_else(|| Error::Io {
        path: path.to_path_buf(),
        source: io::Error::new(io::ErrorKind::InvalidInput, "the path has no parent"),
    })?;

    let temporary = temporary_path(parent, path);

    let result = write_temporary(&temporary, bytes, mode).and_then(|()| {
        fs::rename(&temporary, path).at(path)?;
        sync_directory(parent);

        Ok(())
    });

    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }

    result
}

fn write_temporary(path: &Path, bytes: &[u8], mode: u32) -> Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;

        options.mode(mode);
    }

    #[cfg(not(unix))]
    {
        let _ = mode;
    }

    let mut file = options.open(path).at(path)?;
    file.write_all(bytes).at(path)?;
    file.sync_all().at(path)?;
    drop(file);

    Ok(())
}

fn temporary_path(parent: &Path, destination: &Path) -> PathBuf {
    let name = destination
        .file_name()
        .map(|name| name.to_string_lossy())
        .unwrap_or_default();

    parent.join(format!(".{name}.{}.tmp", random_suffix()))
}

fn random_suffix() -> String {
    let mut bytes = [0_u8; 8];
    rand::thread_rng().fill_bytes(&mut bytes);

    bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>()
}
