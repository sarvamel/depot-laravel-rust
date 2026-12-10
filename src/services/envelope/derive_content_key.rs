use hkdf::Hkdf;
use sha2::Sha256;
use x25519_dalek::{PublicKey, SharedSecret};
use zeroize::Zeroizing;

use crate::error::{Error, Result};

pub(super) fn derive_content_key(
    shared: &SharedSecret,
    ephemeral: &PublicKey,
    recipient: &PublicKey,
) -> Result<Zeroizing<[u8; 32]>> {
    let mut key = Zeroizing::new([0_u8; 32]);

    let hkdf = Hkdf::<Sha256>::new(None, shared.as_bytes());
    let mut info = Vec::with_capacity(36 + 32);
    info.extend_from_slice(b"depot/content/v1/");
    info.extend_from_slice(ephemeral.as_bytes());
    info.extend_from_slice(recipient.as_bytes());

    hkdf.expand(&info, key.as_mut())
        .map_err(|_| Error::Crypto("could not derive the record key".into()))?;

    Ok(key)
}
