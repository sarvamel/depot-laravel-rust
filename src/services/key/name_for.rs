use aes_siv::{Nonce, aead::Aead};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

use crate::error::{Error, Result};
use crate::support::mem::Secret;

use super::siv_cipher::siv_cipher;

/// Encrypts a canonical key into a deterministic, URL-safe file name.
pub(crate) fn name_for(siv_key: &Secret<64>, canonical: &str) -> Result<String> {
    let cipher = siv_cipher(siv_key)?;
    let nonce = [0_u8; 16];

    let nonce_arr: aes_siv::Nonce =
        Nonce::try_from(nonce.as_slice()).map_err(|_| Error::Crypto("bad nonce length".into()))?;
    let ciphertext = cipher
        .encrypt(&nonce_arr, canonical.as_bytes())
        .map_err(|_| Error::Crypto("could not encrypt the record name".into()))?;

    Ok(URL_SAFE_NO_PAD.encode(ciphertext))
}
