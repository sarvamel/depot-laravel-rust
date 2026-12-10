use std::fmt;

use hkdf::Hkdf;
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::{Zeroize, Zeroizing};

use crate::error::{Error, Result};
use crate::support::mem::Secret;

use super::{MASTER_LEN, PRIVATE_KEY_LEN, SIV_KEY_LEN};

/// The key material an open store uses.
pub(crate) struct Keys {
    master: Secret<MASTER_LEN>,
    siv: Secret<SIV_KEY_LEN>,
    private_seed: Secret<PRIVATE_KEY_LEN>,
    public: PublicKey,
    key_id: u16,
}

impl Keys {
    /// Derives the name key, the content key seed, and the public key.
    pub(crate) fn derive(master: Zeroizing<[u8; MASTER_LEN]>, key_id: u16) -> Result<Self> {
        let mut siv = [0_u8; SIV_KEY_LEN];
        expand(&master[..], b"depot/siv-name/v1", &mut siv)?;

        let mut seed = [0_u8; PRIVATE_KEY_LEN];
        expand(&master[..], b"depot/x25519/v1", &mut seed)?;

        let private_seed = Secret::new(seed);
        let secret = StaticSecret::from(*private_seed.expose());
        let public = PublicKey::from(&secret);
        seed.zeroize();

        let keys = Self {
            master: Secret::new(*master),
            siv: Secret::new(siv),
            private_seed,
            public,
            key_id,
        };

        siv.zeroize();

        Ok(keys)
    }

    pub(crate) fn siv(&self) -> &Secret<SIV_KEY_LEN> {
        &self.siv
    }

    pub(crate) fn public(&self) -> &PublicKey {
        &self.public
    }

    pub(crate) fn private_seed(&self) -> &Secret<PRIVATE_KEY_LEN> {
        &self.private_seed
    }

    pub(crate) fn key_id(&self) -> u16 {
        self.key_id
    }

    pub(super) fn master(&self) -> &Secret<MASTER_LEN> {
        &self.master
    }
}

impl fmt::Debug for Keys {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Keys")
            .field("key_id", &self.key_id)
            .field("master", &"[redacted]")
            .field("siv", &"[redacted]")
            .field("private_seed", &"[redacted]")
            .field("public", &self.public)
            .finish()
    }
}

fn expand(ikm: &[u8], info: &[u8], output: &mut [u8]) -> Result<()> {
    Hkdf::<Sha256>::new(None, ikm)
        .expand(info, output)
        .map_err(|_| Error::Crypto("could not derive a subkey".into()))
}

#[cfg(test)]
pub(crate) fn test_keys() -> Keys {
    Keys::derive(Zeroizing::new([0x42; MASTER_LEN]), 1).expect("the fixed test master key derives")
}
