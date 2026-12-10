use std::path::Path;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use rand::{RngCore, rngs::OsRng};

use crate::error::Result;
use crate::support::fsutil;

use super::derive_kek::derive_kek;
use super::keyring_path::keyring_path;
use super::open::open;
use super::wrap_master::wrap_master;
use super::{ARGON2_M_COST, ARGON2_P_COST, ARGON2_T_COST, KDF, KeyringFile, SALT_LEN, VERSION};

/// Re-wraps the master key with a new passphrase, leaving records untouched.
pub(crate) fn rewrap(root: &Path, old_passphrase: &str, new_passphrase: &str) -> Result<()> {
    let path = keyring_path(root);
    let keys = open(root, old_passphrase)?;

    let mut salt = [0_u8; SALT_LEN];
    OsRng.fill_bytes(&mut salt);

    let kek = derive_kek(new_passphrase, &salt, ARGON2_M_COST, ARGON2_T_COST, ARGON2_P_COST)?;
    let wrapped = wrap_master(&kek, keys.master().expose())?;

    let file = KeyringFile {
        version: VERSION,
        kdf: KDF.to_owned(),
        m_cost: ARGON2_M_COST,
        t_cost: ARGON2_T_COST,
        p_cost: ARGON2_P_COST,
        salt: STANDARD.encode(salt),
        key_id: keys.key_id(),
        wrapped_master: STANDARD.encode(wrapped),
    };

    let json = serde_json::to_vec_pretty(&file)?;
    fsutil::write_atomic_replace(&path, &json, 0o600)?;

    Ok(())
}
