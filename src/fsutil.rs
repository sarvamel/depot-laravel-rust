use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};

use rand::RngCore;

use crate::error::{Error, IoContext, Result};

/// Creates a directory and sets its permissions to the owner only.
///
/// An existing directory keeps its permissions on the parent paths. The final
/// directory is restricted on every call because it holds keys, locks, or
/// records.
pub(crate) fn create_private_dir(path: &Path) -> Result<()> {
    fs::create_dir_all(path).at(path)?;
    set_private_dir(path)
}

/// Restricts a directory to the owner where the platform supports it.
pub(crate) fn set_private_dir(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).at(path)?;
    }

    Ok(())
}

/// Creates a directory tree without changing the permissions of existing paths.
pub(crate) fn ensure_dir(path: &Path) -> Result<()> {
    let existed = path.exists();

    fs::create_dir_all(path).at(path)?;

    if !existed {
        set_private_dir(path)?;
    }

    Ok(())
}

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

/// Writes bytes to a temporary file and renames it over the destination.
///
/// The rename is atomic on the same filesystem. The temporary file lives in the
/// destination directory so the rename never crosses a filesystem boundary.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8], mode: u32) -> Result<()> {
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
