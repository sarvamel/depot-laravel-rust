//! Where the master key comes from.

use std::{fmt, path::Path};

use zeroize::Zeroizing;

use crate::error::Result;
use crate::services::keyring::{self, KeyringFile};

/// Supplies the master key that opens a depot keyring.
///
/// The passphrase provider is the default. A future provider can fetch the key
/// from a KMS, an HSM, or a separate reader process without changing the store
/// API.
pub trait KeyProvider: Send + Sync {
    /// Returns the 32-byte master key that unwraps the keyring file at
    /// `keyring_path`.
    ///
    /// # Errors
    ///
    /// Returns an error when the key cannot be read or when it does not open
    /// the keyring.
    fn master_key(&self, keyring_path: &Path) -> Result<Zeroizing<[u8; 32]>>;
}

/// A [`KeyProvider`] that derives the key-encryption key from a passphrase.
///
/// The passphrase is kept in zeroizing memory. Deriving the key runs Argon2id
/// with the parameters recorded in the keyring file.
#[derive(Clone)]
pub struct PassphraseKeyProvider {
    passphrase: Zeroizing<String>,
}

impl PassphraseKeyProvider {
    /// Creates a provider from a passphrase.
    pub fn new(passphrase: impl Into<String>) -> Self {
        Self {
            passphrase: Zeroizing::new(passphrase.into()),
        }
    }
}

impl KeyProvider for PassphraseKeyProvider {
    fn master_key(&self, keyring_path: &Path) -> Result<Zeroizing<[u8; 32]>> {
        let file = keyring::load(keyring_path)?;
        let salt = file.salt()?;
        let wrapped = file.wrapped_master()?;

        unwrap(&self.passphrase, &file, &salt, &wrapped)
    }
}

impl fmt::Debug for PassphraseKeyProvider {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("PassphraseKeyProvider([redacted])")
    }
}

fn unwrap(passphrase: &str, file: &KeyringFile, salt: &[u8], wrapped: &[u8]) -> Result<Zeroizing<[u8; 32]>> {
    let kek = keyring::derive_kek(passphrase, salt, file.m_cost, file.t_cost, file.p_cost)?;

    keyring::unwrap_master(&kek, wrapped)
}
