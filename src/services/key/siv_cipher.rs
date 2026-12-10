use aes_siv::{Aes256SivAead, aead::KeyInit};

use crate::error::{Error, Result};
use crate::support::mem::Secret;

pub(super) fn siv_cipher(siv_key: &Secret<64>) -> Result<Aes256SivAead> {
    Aes256SivAead::new_from_slice(siv_key.expose())
        .map_err(|_| Error::Crypto("the name key has the wrong length".into()))
}
