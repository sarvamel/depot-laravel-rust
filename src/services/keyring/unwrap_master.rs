use chacha20poly1305::{
    ChaCha20Poly1305, Key, Nonce,
    aead::{Aead, KeyInit, Payload},
};
use zeroize::Zeroizing;

use crate::error::{Error, Result};

use super::{MASTER_LEN, WRAP_AAD, WRAP_NONCE_LEN};

pub(crate) fn unwrap_master(kek: &[u8; 32], wrapped: &[u8]) -> Result<Zeroizing<[u8; MASTER_LEN]>> {
    if wrapped.len() < WRAP_NONCE_LEN + MASTER_LEN + 16 {
        return Err(Error::Keyring("the wrapped master key is truncated".into()));
    }

    let (nonce, ciphertext) = wrapped.split_at(WRAP_NONCE_LEN);
    let key: chacha20poly1305::Key =
        Key::try_from(kek.as_slice()).map_err(|_| Error::Keyring("bad key length".into()))?;
    let cipher = ChaCha20Poly1305::new(&key);

    let nonce_arr: [u8; WRAP_NONCE_LEN] = nonce
        .try_into()
        .map_err(|_| Error::Keyring("bad nonce length".into()))?;
    let nonce_ref: chacha20poly1305::Nonce =
        Nonce::try_from(nonce_arr.as_slice()).map_err(|_| Error::Keyring("bad nonce length".into()))?;
    let plaintext = Zeroizing::new(
        cipher
            .decrypt(
                &nonce_ref,
                Payload {
                    msg: ciphertext,
                    aad: WRAP_AAD,
                },
            )
            .map_err(|_| Error::WrongPassphrase)?,
    );

    if plaintext.len() != MASTER_LEN {
        return Err(Error::Keyring("the master key has the wrong length".into()));
    }

    let mut master = Zeroizing::new([0_u8; MASTER_LEN]);
    master.copy_from_slice(&plaintext);

    Ok(master)
}
