use std::path::Path;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use fs2::FileExt;
use rand::{RngCore, rngs::OsRng};
use zeroize::Zeroizing;

use crate::error::{Error, Result};
use crate::support::fsutil;

use super::derive_kek::derive_kek;
use super::keyring_path::keyring_path;
use super::wrap_master::wrap_master;
use super::{ARGON2_M_COST, ARGON2_P_COST, ARGON2_T_COST, KDF, KeyringFile, Keys, MASTER_LEN, SALT_LEN, VERSION};

/// Creates a keyring and returns the keys it seals.
pub(crate) fn create(root: &Path, passphrase: &str) -> Result<Keys> {
    let path = keyring_path(root);

    fsutil::ensure_dir(root)?;
    let depot_dir = root.join(".depot");
    fsutil::create_private_dir(&depot_dir)?;

    let lock_path = depot_dir.join("keyring.init.lock");
    let lock_file = fsutil::open_lock_file(&lock_path)?;
    lock_file.lock_exclusive().map_err(|error| {
        Error::Keyring(format!(
            "could not lock keyring initialization for {}: {error}",
            root.display()
        ))
    })?;

    let result = (|| {
        if path.exists() {
            return Err(Error::AlreadyInitialized(root.to_path_buf()));
        }

        let mut master = Zeroizing::new([0_u8; MASTER_LEN]);
        OsRng.fill_bytes(master.as_mut());

        let mut salt = [0_u8; SALT_LEN];
        OsRng.fill_bytes(&mut salt);

        let key_id = 1;
        let kek = derive_kek(passphrase, &salt, ARGON2_M_COST, ARGON2_T_COST, ARGON2_P_COST)?;
        let wrapped = wrap_master(&kek, &master)?;

        let file = KeyringFile {
            version: VERSION,
            kdf: KDF.to_owned(),
            m_cost: ARGON2_M_COST,
            t_cost: ARGON2_T_COST,
            p_cost: ARGON2_P_COST,
            salt: STANDARD.encode(salt),
            key_id,
            wrapped_master: STANDARD.encode(wrapped),
        };

        let json = serde_json::to_vec_pretty(&file)?;
        // Write atomically; under exclusive lock this is the creator.
        fsutil::write_atomic_replace(&path, &json, 0o600)?;
        Keys::derive(master, key_id)
    })();

    let _ = fs2::FileExt::unlock(&lock_file);
    result
}
