use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

use super::SALT_LEN;

/// The public metadata of a keyring file.
///
/// The master key itself is stored wrapped, so this type is safe to expose to a
/// [`KeyProvider`] that unwraps it.
#[derive(Serialize, Deserialize)]
pub(crate) struct KeyringFile {
    pub(super) version: u8,
    pub(super) kdf: String,
    pub(crate) key_id: u16,
    pub(crate) m_cost: u32,
    pub(crate) t_cost: u32,
    pub(crate) p_cost: u32,
    pub(super) salt: String,
    pub(super) wrapped_master: String,
}

impl KeyringFile {
    /// Decodes the salt.
    pub(crate) fn salt(&self) -> Result<Vec<u8>> {
        let salt = STANDARD
            .decode(&self.salt)
            .map_err(|_| Error::Keyring("the salt is not base64".into()))?;

        if salt.len() != SALT_LEN {
            return Err(Error::Keyring(format!(
                "the salt is {} bytes, expected {SALT_LEN}",
                salt.len()
            )));
        }

        Ok(salt)
    }

    /// Decodes the wrapped master key.
    pub(crate) fn wrapped_master(&self) -> Result<Vec<u8>> {
        STANDARD
            .decode(&self.wrapped_master)
            .map_err(|_| Error::Keyring("the wrapped master key is not base64".into()))
    }
}
