use chacha20poly1305::{
    ChaCha20Poly1305, Key, Nonce,
    aead::{Aead, KeyInit, Payload},
};
use x25519_dalek::{PublicKey, StaticSecret};

use crate::error::{Error, Result};
use crate::services::keyring::Keys;

use super::associated_data::associated_data;
use super::derive_content_key::derive_content_key;
use super::{ALG_X25519_CHACHA20_POLY1305, HEADER_LEN, MAGIC, NONCE_LEN, OVERHEAD, VERSION};

/// Decrypts a value sealed by [`seal`].
pub(crate) fn open(keys: &Keys, canonical: &str, envelope: &[u8]) -> Result<Vec<u8>> {
    if envelope.len() < OVERHEAD {
        return Err(Error::Record("the record is shorter than its header".into()));
    }

    let (header, ciphertext) = envelope.split_at(HEADER_LEN);

    if &header[..6] != MAGIC {
        return Err(Error::Record("the record has an unknown magic value".into()));
    }

    if header[6] != VERSION {
        return Err(Error::Record(format!(
            "the record has unsupported version {}",
            header[6]
        )));
    }

    if header[7] != ALG_X25519_CHACHA20_POLY1305 {
        return Err(Error::Record(format!(
            "the record uses unsupported algorithm {}",
            header[7]
        )));
    }

    let key_id = u16::from_le_bytes([header[8], header[9]]);

    if key_id != keys.key_id() {
        return Err(Error::Crypto(format!(
            "the record uses key id {key_id}, but this store uses {}",
            keys.key_id()
        )));
    }

    let mut ephemeral = [0_u8; 32];
    ephemeral.copy_from_slice(&header[10..42]);
    let ephemeral_public = PublicKey::from(ephemeral);

    let mut nonce = [0_u8; NONCE_LEN];
    nonce.copy_from_slice(&header[42..54]);

    let secret = StaticSecret::from(*keys.private_seed().expose());
    let shared = secret.diffie_hellman(&ephemeral_public);
    let key = derive_content_key(&shared, &ephemeral_public, keys.public())?;
    let aad = associated_data(keys.key_id(), canonical);

    let key_arr: chacha20poly1305::Key =
        Key::try_from(key.as_slice()).map_err(|_| Error::Crypto("bad key length".into()))?;
    let nonce_arr: chacha20poly1305::Nonce =
        Nonce::try_from(nonce.as_slice()).map_err(|_| Error::Crypto("bad nonce length".into()))?;
    ChaCha20Poly1305::new(&key_arr)
        .decrypt(
            &nonce_arr,
            Payload {
                msg: ciphertext,
                aad: &aad,
            },
        )
        .map_err(|_| Error::Record("the record failed authentication".into()))
}

#[cfg(test)]
mod tests {
    use super::super::seal::seal;
    use super::*;
    use crate::services::keyring::test_keys;
    use zeroize::Zeroizing;

    #[test]
    fn round_trip() {
        let keys = test_keys();
        let sealed = seal(&keys, "users/a", b"hello").expect("seal");

        assert_eq!(open(&keys, "users/a", &sealed).expect("open"), b"hello");
    }

    #[test]
    fn a_changed_byte_fails() {
        let keys = test_keys();
        let mut sealed = seal(&keys, "users/a", b"hello").expect("seal");
        let last = sealed.len() - 1;
        sealed[last] ^= 0x01;

        assert!(open(&keys, "users/a", &sealed).is_err());
    }

    #[test]
    fn a_changed_key_id_fails() {
        let keys = test_keys();
        let mut sealed = seal(&keys, "users/a", b"hello").expect("seal");
        sealed[8] ^= 0x01;

        assert!(open(&keys, "users/a", &sealed).is_err());
    }

    #[test]
    fn another_canonical_key_fails() {
        let keys = test_keys();
        let sealed = seal(&keys, "users/a", b"hello").expect("seal");

        assert!(open(&keys, "users/b", &sealed).is_err());
    }

    #[test]
    fn another_store_key_fails() {
        let keys = test_keys();
        let sealed = seal(&keys, "users/a", b"hello").expect("seal");
        let other = Keys::derive(Zeroizing::new([0x24; 32]), 1).expect("derive");

        assert!(open(&other, "users/a", &sealed).is_err());
    }
}
