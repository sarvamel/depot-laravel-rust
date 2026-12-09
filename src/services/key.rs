//! Key validation and deterministic name encryption.

use aes_siv::{
    Aes256SivAead, Nonce,
    aead::{Aead, KeyInit},
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

use crate::error::{Error, Result};
use crate::support::mem::Secret;

/// The maximum length of a canonical key.
pub(crate) const MAX_KEY_BYTES: usize = 128;
/// The maximum length of one key segment.
pub(crate) const MAX_SEGMENT_BYTES: usize = 64;
/// The maximum number of segments in a canonical key.
pub(crate) const MAX_DEPTH: usize = 8;

/// Validates a canonical key such as `users/01j9abc`.
pub(crate) fn validate_key(key: &str) -> Result<()> {
    if key.is_empty() {
        return Err(Error::InvalidKey("the key is empty".into()));
    }

    if key.len() > MAX_KEY_BYTES {
        return Err(Error::InvalidKey(format!(
            "the key is {} bytes, above the {MAX_KEY_BYTES} byte limit",
            key.len()
        )));
    }

    if key.starts_with('/') || key.ends_with('/') {
        return Err(Error::InvalidKey("the key cannot start or end with a separator".into()));
    }

    let mut depth = 0;
    for segment in key.split('/') {
        depth += 1;

        if depth > MAX_DEPTH {
            return Err(Error::InvalidKey(format!("the key has more than {MAX_DEPTH} segments")));
        }

        validate_segment(segment)?;
    }

    Ok(())
}

/// Validates one segment of a canonical key.
pub(crate) fn validate_segment(segment: &str) -> Result<()> {
    if segment.is_empty() {
        return Err(Error::InvalidKey("a key segment is empty".into()));
    }

    if segment.len() > MAX_SEGMENT_BYTES {
        return Err(Error::InvalidKey(format!(
            "the segment {segment:?} is {} bytes, above the {MAX_SEGMENT_BYTES} byte limit",
            segment.len()
        )));
    }

    if !segment
        .bytes()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_' || byte == b'-')
    {
        return Err(Error::InvalidKey(format!(
            "the segment {segment:?} may only contain lowercase letters, digits, '_' and '-'"
        )));
    }

    Ok(())
}

/// Encrypts a canonical key into a deterministic, URL-safe file name.
pub(crate) fn name_for(siv_key: &Secret<64>, canonical: &str) -> Result<String> {
    let cipher = siv_cipher(siv_key)?;
    let nonce = [0_u8; 16];

    let nonce_arr: aes_siv::Nonce = Nonce::try_from(nonce.as_slice())
        .map_err(|_| Error::Crypto("bad nonce length".into()))?;
    let ciphertext = cipher
        .encrypt(&nonce_arr, canonical.as_bytes())
        .map_err(|_| Error::Crypto("could not encrypt the record name".into()))?;

    Ok(URL_SAFE_NO_PAD.encode(ciphertext))
}

/// Recovers a canonical key from a file name produced by [`name_for`].
pub(crate) fn key_for_name(siv_key: &Secret<64>, name: &str) -> Result<String> {
    let ciphertext = URL_SAFE_NO_PAD
        .decode(name)
        .map_err(|_| Error::Record(format!("the record name {name:?} is not base64url")))?;

    let nonce = [0_u8; 16];
    let nonce_arr: aes_siv::Nonce = Nonce::try_from(nonce.as_slice())
        .map_err(|_| Error::Crypto("bad nonce length".into()))?;
    let plaintext = siv_cipher(siv_key)?
        .decrypt(&nonce_arr, ciphertext.as_ref())
        .map_err(|_| Error::Record(format!("the record name {name:?} failed authentication")))?;

    let canonical =
        String::from_utf8(plaintext).map_err(|_| Error::Record(format!("the record name {name:?} is not UTF-8")))?;

    validate_key(&canonical)?;

    Ok(canonical)
}

fn siv_cipher(siv_key: &Secret<64>) -> Result<Aes256SivAead> {
    Aes256SivAead::new_from_slice(siv_key.expose())
        .map_err(|_| Error::Crypto("the name key has the wrong length".into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::keyring::test_keys;

    fn name(canonical: &str) -> String {
        name_for(test_keys().siv(), canonical).expect("name")
    }

    #[test]
    fn names_are_deterministic() {
        assert_eq!(name("users/a"), name("users/a"));
        assert_ne!(name("users/a"), name("users/b"));
    }

    #[test]
    fn names_do_not_contain_the_plaintext() {
        let name = name("users/01j9abc");

        assert!(!name.contains("users"));
        assert!(!name.contains("01j9abc"));
        assert!(
            name.bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        );
    }

    #[test]
    fn names_round_trip() {
        let keys = test_keys();
        let name = name_for(keys.siv(), "users/a").expect("name");

        assert_eq!(key_for_name(keys.siv(), &name).expect("key"), "users/a");
    }

    #[test]
    fn a_changed_name_fails() {
        let keys = test_keys();
        let mut name = name_for(keys.siv(), "users/a").expect("name");

        name.replace_range(..1, "A");

        assert!(key_for_name(keys.siv(), &name).is_err());
    }

    #[test]
    fn keys_reject_unsafe_segments() {
        for key in ["", "users/", "/users", "users//a", "users/../a", "users/A", "users/a b"] {
            assert!(validate_key(key).is_err(), "{key:?} must be rejected");
        }

        assert!(validate_key("users/a").is_ok());
        assert!(validate_key("users/01j9-abc_def").is_ok());
    }
}
