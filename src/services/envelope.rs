//! The per-record envelope: X25519, HKDF-SHA256, and ChaCha20-Poly1305.

use chacha20poly1305::{
    ChaCha20Poly1305, Key, Nonce,
    aead::{Aead, KeyInit, Payload},
};
use hkdf::Hkdf;
use rand::{RngCore, rngs::OsRng};
use sha2::Sha256;
use x25519_dalek::{EphemeralSecret, PublicKey, SharedSecret, StaticSecret};
use zeroize::Zeroizing;

use crate::error::{Error, Result};
use crate::services::keyring::Keys;

/// The bytes a record envelope adds around the encrypted value.
pub(crate) const OVERHEAD: usize = HEADER_LEN + TAG_LEN;

const MAGIC: &[u8; 6] = b"DEPOT1";
const VERSION: u8 = 1;
const ALG_X25519_CHACHA20_POLY1305: u8 = 1;
const HEADER_LEN: usize = 6 + 1 + 1 + 2 + 32 + 12;
const TAG_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const CONTENT_AAD: &[u8] = b"depot-record-v1";

/// Encrypts a value for the store's public key.
///
/// The canonical key is bound to the ciphertext as associated data, so a record
/// moved to another key fails to decrypt.
pub(crate) fn seal(keys: &Keys, canonical: &str, plaintext: &[u8]) -> Result<Vec<u8>> {
    let ephemeral = EphemeralSecret::random_from_rng(OsRng);
    let ephemeral_public = PublicKey::from(&ephemeral);
    let shared = ephemeral.diffie_hellman(keys.public());

    let key = derive_content_key(&shared, &ephemeral_public, keys.public())?;
    let mut nonce = [0_u8; NONCE_LEN];
    OsRng.fill_bytes(&mut nonce);

    let header = header(keys.key_id(), &ephemeral_public, &nonce);
    let aad = associated_data(keys.key_id(), canonical);

    let key_arr: chacha20poly1305::Key = Key::try_from(key.as_slice())
        .map_err(|_| Error::Crypto("bad key length".into()))?;
    let nonce_arr: chacha20poly1305::Nonce = Nonce::try_from(nonce.as_slice())
        .map_err(|_| Error::Crypto("bad nonce length".into()))?;
    let ciphertext = ChaCha20Poly1305::new(&key_arr)
        .encrypt(
            &nonce_arr,
            Payload {
                msg: plaintext,
                aad: &aad,
            },
        )
        .map_err(|_| Error::Crypto("could not encrypt the record".into()))?;

    let mut envelope = Vec::with_capacity(OVERHEAD + plaintext.len());
    envelope.extend_from_slice(&header);
    envelope.extend_from_slice(&ciphertext);

    Ok(envelope)
}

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

    let key_arr: chacha20poly1305::Key = Key::try_from(key.as_slice())
        .map_err(|_| Error::Crypto("bad key length".into()))?;
    let nonce_arr: chacha20poly1305::Nonce = Nonce::try_from(nonce.as_slice())
        .map_err(|_| Error::Crypto("bad nonce length".into()))?;
    Ok(ChaCha20Poly1305::new(&key_arr)
        .decrypt(
            &nonce_arr,
            Payload {
                msg: ciphertext,
                aad: &aad,
            },
        )
        .map_err(|_| Error::Record("the record failed authentication".into()))?)
}

fn header(key_id: u16, ephemeral: &PublicKey, nonce: &[u8; NONCE_LEN]) -> Vec<u8> {
    let mut header = Vec::with_capacity(HEADER_LEN);
    header.extend_from_slice(MAGIC);
    header.push(VERSION);
    header.push(ALG_X25519_CHACHA20_POLY1305);
    header.extend_from_slice(&key_id.to_le_bytes());
    header.extend_from_slice(ephemeral.as_bytes());
    header.extend_from_slice(nonce);

    header
}

fn associated_data(key_id: u16, canonical: &str) -> Vec<u8> {
    let mut aad = Vec::with_capacity(CONTENT_AAD.len() + 2 + canonical.len());
    aad.extend_from_slice(CONTENT_AAD);
    aad.extend_from_slice(&key_id.to_le_bytes());
    aad.extend_from_slice(canonical.as_bytes());

    aad
}

fn derive_content_key(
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::keyring::test_keys;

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
