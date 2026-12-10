use std::path::Path;

use zeroize::Zeroizing;

use crate::error::Result;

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
