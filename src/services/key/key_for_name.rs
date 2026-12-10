use aes_siv::{Nonce, aead::Aead};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

use crate::error::{Error, Result};
use crate::support::mem::Secret;

use super::siv_cipher::siv_cipher;
use super::validate_key::validate_key;

/// Recovers a canonical key from a file name produced by [`name_for`].
pub(crate) fn key_for_name(siv_key: &Secret<64>, name: &str) -> Result<String> {
    let ciphertext = URL_SAFE_NO_PAD
        .decode(name)
        .map_err(|_| Error::Record(format!("the record name {name:?} is not base64url")))?;

    let nonce = [0_u8; 16];
    let nonce_arr: aes_siv::Nonce =
        Nonce::try_from(nonce.as_slice()).map_err(|_| Error::Crypto("bad nonce length".into()))?;
    let plaintext = siv_cipher(siv_key)?
        .decrypt(&nonce_arr, ciphertext.as_ref())
        .map_err(|_| Error::Record(format!("the record name {name:?} failed authentication")))?;

    let canonical =
        String::from_utf8(plaintext).map_err(|_| Error::Record(format!("the record name {name:?} is not UTF-8")))?;

    validate_key(&canonical)?;

    Ok(canonical)
}

#[cfg(test)]
mod tests {
    use super::super::name_for::name_for;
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
