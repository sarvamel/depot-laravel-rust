use chacha20poly1305::{
    ChaCha20Poly1305, Key, Nonce,
    aead::{Aead, KeyInit, Payload},
};
use rand::{RngCore, rngs::OsRng};
use x25519_dalek::{EphemeralSecret, PublicKey};

use crate::error::{Error, Result};
use crate::services::keyring::Keys;

use super::associated_data::associated_data;
use super::derive_content_key::derive_content_key;
use super::{ALG_X25519_CHACHA20_POLY1305, HEADER_LEN, MAGIC, NONCE_LEN, OVERHEAD, VERSION};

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

    let key_arr: chacha20poly1305::Key =
        Key::try_from(key.as_slice()).map_err(|_| Error::Crypto("bad key length".into()))?;
    let nonce_arr: chacha20poly1305::Nonce =
        Nonce::try_from(nonce.as_slice()).map_err(|_| Error::Crypto("bad nonce length".into()))?;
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
