use chacha20poly1305::{
    ChaCha20Poly1305, Key, Nonce,
    aead::{Aead, KeyInit, Payload},
};
use rand::{RngCore, rngs::OsRng};

use crate::error::{Error, Result};

use super::{MASTER_LEN, WRAP_AAD, WRAP_NONCE_LEN};

pub(crate) fn wrap_master(kek: &[u8; 32], master: &[u8; MASTER_LEN]) -> Result<Vec<u8>> {
    let key: chacha20poly1305::Key =
        Key::try_from(kek.as_slice()).map_err(|_| Error::Keyring("bad key length".into()))?;
    let cipher = ChaCha20Poly1305::new(&key);

    let mut nonce = [0_u8; WRAP_NONCE_LEN];
    OsRng.fill_bytes(&mut nonce);

    let nonce_arr: chacha20poly1305::Nonce =
        Nonce::try_from(nonce.as_slice()).map_err(|_| Error::Keyring("bad nonce length".into()))?;
    let ciphertext = cipher
        .encrypt(
            &nonce_arr,
            Payload {
                msg: master,
                aad: WRAP_AAD,
            },
        )
        .map_err(|_| Error::Keyring("could not wrap the master key".into()))?;

    let mut wrapped = Vec::with_capacity(WRAP_NONCE_LEN + ciphertext.len());
    wrapped.extend_from_slice(&nonce);
    wrapped.extend_from_slice(&ciphertext);

    Ok(wrapped)
}
