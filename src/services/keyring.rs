//! The passphrase-sealed master key and the subkeys derived from it.

use std::{
    fmt, fs,
    path::{Path, PathBuf},
};

use argon2::{Algorithm, Argon2, Params, Version};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use chacha20poly1305::{
    ChaCha20Poly1305, Key, Nonce,
    aead::{Aead, KeyInit, Payload},
};
use hkdf::Hkdf;
use rand::{RngCore, rngs::OsRng};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::{Zeroize, Zeroizing};

use crate::error::{Error, IoContext, Result};
use crate::services::key_provider::{KeyProvider, PassphraseKeyProvider};
use crate::support::{fsutil, mem::Secret};
use fs2::FileExt;

const VERSION: u8 = 1;
const KDF: &str = "argon2id";
const SALT_LEN: usize = 16;
const MASTER_LEN: usize = 32;
pub(crate) const SIV_KEY_LEN: usize = 64;
pub(crate) const PRIVATE_KEY_LEN: usize = 32;
const WRAP_NONCE_LEN: usize = 12;
const WRAP_AAD: &[u8] = b"depot-keyring-v1";

// OWASP's first recommended Argon2id setting (19 MiB, two passes, one lane).
const ARGON2_M_COST: u32 = 19_456;
const ARGON2_T_COST: u32 = 2;
const ARGON2_P_COST: u32 = 1;

// Bounds for parameters read from disk, so a malformed keyring cannot ask for
// an unreasonable allocation or an endless derivation.
const MIN_M_COST: u32 = 8;
const MAX_M_COST: u32 = 1_048_576;
const MAX_T_COST: u32 = 16;
const MAX_P_COST: u32 = 8;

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

    fn master(&self) -> &Secret<MASTER_LEN> {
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

/// Returns the path of the keyring file for a store root.
pub(crate) fn keyring_path(root: &Path) -> PathBuf {
    root.join(".depot").join("keyring.json")
}

/// Returns whether a keyring exists for a store root.
pub(crate) fn exists(root: &Path) -> bool {
    keyring_path(root).is_file()
}

/// Creates a keyring and returns the keys it seals.
pub(crate) fn create(root: &Path, passphrase: &str) -> Result<Keys> {
    let path = keyring_path(root);

    fsutil::ensure_dir(root)?;
    let depot_dir = root.join(".depot");
    fsutil::create_private_dir(&depot_dir)?;

    let lock_path = depot_dir.join("keyring.init.lock");
    let lock_file = fsutil::open_lock_file(&lock_path)?;
    lock_file.lock_exclusive().map_err(|error| {
        Error::Keyring(format!(
            "could not lock keyring initialization for {}: {error}",
            root.display()
        ))
    })?;

    let result = (|| {
        if path.exists() {
            return Err(Error::AlreadyInitialized(root.to_path_buf()));
        }

        let mut master = Zeroizing::new([0_u8; MASTER_LEN]);
        OsRng.fill_bytes(master.as_mut());

        let mut salt = [0_u8; SALT_LEN];
        OsRng.fill_bytes(&mut salt);

        let key_id = 1;
        let kek = derive_kek(passphrase, &salt, ARGON2_M_COST, ARGON2_T_COST, ARGON2_P_COST)?;
        let wrapped = wrap_master(&kek, &master)?;

        let file = KeyringFile {
            version: VERSION,
            kdf: KDF.to_owned(),
            m_cost: ARGON2_M_COST,
            t_cost: ARGON2_T_COST,
            p_cost: ARGON2_P_COST,
            salt: STANDARD.encode(salt),
            key_id,
            wrapped_master: STANDARD.encode(wrapped),
        };

        let json = serde_json::to_vec_pretty(&file)?;
        // Write atomically; under exclusive lock this is the creator.
        fsutil::write_atomic_replace(&path, &json, 0o600)?;
        Keys::derive(master, key_id)
    })();

    let _ = fs2::FileExt::unlock(&lock_file);
    result
}

/// Opens an existing keyring with a passphrase.
pub(crate) fn open(root: &Path, passphrase: &str) -> Result<Keys> {
    open_with(root, &PassphraseKeyProvider::new(passphrase))
}

/// Opens an existing keyring with a key provider.
pub(crate) fn open_with(root: &Path, provider: &dyn KeyProvider) -> Result<Keys> {
    let path = keyring_path(root);

    if !path.is_file() {
        return Err(Error::NotInitialized(root.to_path_buf()));
    }

    let file = load(&path)?;
    let master = provider.master_key(&path)?;

    Keys::derive(master, file.key_id)
}

/// Re-wraps the master key with a new passphrase, leaving records untouched.
pub(crate) fn rewrap(root: &Path, old_passphrase: &str, new_passphrase: &str) -> Result<()> {
    let path = keyring_path(root);
    let keys = open(root, old_passphrase)?;

    let mut salt = [0_u8; SALT_LEN];
    OsRng.fill_bytes(&mut salt);

    let kek = derive_kek(new_passphrase, &salt, ARGON2_M_COST, ARGON2_T_COST, ARGON2_P_COST)?;
    let wrapped = wrap_master(&kek, keys.master().expose())?;

    let file = KeyringFile {
        version: VERSION,
        kdf: KDF.to_owned(),
        m_cost: ARGON2_M_COST,
        t_cost: ARGON2_T_COST,
        p_cost: ARGON2_P_COST,
        salt: STANDARD.encode(salt),
        key_id: keys.key_id,
        wrapped_master: STANDARD.encode(wrapped),
    };

    let json = serde_json::to_vec_pretty(&file)?;
    fsutil::write_atomic_replace(&path, &json, 0o600)?;

    Ok(())
}

/// The public metadata of a keyring file.
///
/// The master key itself is stored wrapped, so this type is safe to expose to a
/// [`KeyProvider`] that unwraps it.
#[derive(Serialize, Deserialize)]
pub(crate) struct KeyringFile {
    version: u8,
    kdf: String,
    pub(crate) key_id: u16,
    pub(crate) m_cost: u32,
    pub(crate) t_cost: u32,
    pub(crate) p_cost: u32,
    salt: String,
    wrapped_master: String,
}

impl KeyringFile {
    /// Decodes the salt.
    pub(crate) fn salt(&self) -> Result<Vec<u8>> {
        let salt = STANDARD
            .decode(&self.salt)
            .map_err(|_| Error::Keyring("the salt is not base64".into()))?;

        if salt.len() != SALT_LEN {
            return Err(Error::Keyring(format!(
                "the salt is {} bytes, expected {SALT_LEN}",
                salt.len()
            )));
        }

        Ok(salt)
    }

    /// Decodes the wrapped master key.
    pub(crate) fn wrapped_master(&self) -> Result<Vec<u8>> {
        STANDARD
            .decode(&self.wrapped_master)
            .map_err(|_| Error::Keyring("the wrapped master key is not base64".into()))
    }
}

/// Reads and validates a keyring file.
pub(crate) fn load(path: &Path) -> Result<KeyringFile> {
    let bytes = fs::read(path).at(path)?;
    let file: KeyringFile = serde_json::from_slice(&bytes)
        .map_err(|error| Error::Keyring(format!("cannot parse {}: {error}", path.display())))?;

    if file.version != VERSION {
        return Err(Error::Keyring(format!("unsupported keyring version {}", file.version)));
    }

    if file.kdf != KDF {
        return Err(Error::Keyring(format!(
            "unsupported key derivation function {:?}",
            file.kdf
        )));
    }

    validate_params(file.m_cost, file.t_cost, file.p_cost)?;

    if file.key_id == 0 {
        return Err(Error::Keyring("the key id is zero".into()));
    }

    // Decode both fields now so a provider sees a well-formed file.
    let _ = file.salt()?;
    let _ = file.wrapped_master()?;

    Ok(file)
}

fn validate_params(m_cost: u32, t_cost: u32, p_cost: u32) -> Result<()> {
    if !(MIN_M_COST..=MAX_M_COST).contains(&m_cost) {
        return Err(Error::Keyring(format!(
            "the memory cost {m_cost} is outside {MIN_M_COST}..={MAX_M_COST}"
        )));
    }

    if !(1..=MAX_T_COST).contains(&t_cost) {
        return Err(Error::Keyring(format!(
            "the time cost {t_cost} is outside 1..={MAX_T_COST}"
        )));
    }

    if !(1..=MAX_P_COST).contains(&p_cost) {
        return Err(Error::Keyring(format!(
            "the parallelism {p_cost} is outside 1..={MAX_P_COST}"
        )));
    }

    Ok(())
}

pub(crate) fn derive_kek(
    passphrase: &str,
    salt: &[u8],
    m_cost: u32,
    t_cost: u32,
    p_cost: u32,
) -> Result<Zeroizing<[u8; 32]>> {
    let params = Params::new(m_cost, t_cost, p_cost, Some(32))
        .map_err(|error| Error::Keyring(format!("invalid Argon2 parameters: {error}")))?;

    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

    let mut kek = Zeroizing::new([0_u8; 32]);
    argon2
        .hash_password_into(passphrase.as_bytes(), salt, kek.as_mut())
        .map_err(|error| Error::Keyring(format!("key derivation failed: {error}")))?;

    Ok(kek)
}

fn wrap_master(kek: &[u8; 32], master: &[u8; MASTER_LEN]) -> Result<Vec<u8>> {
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

fn expand(ikm: &[u8], info: &[u8], output: &mut [u8]) -> Result<()> {
    Hkdf::<Sha256>::new(None, ikm)
        .expand(info, output)
        .map_err(|_| Error::Crypto("could not derive a subkey".into()))
}

#[cfg(test)]
pub(crate) fn test_keys() -> Keys {
    Keys::derive(Zeroizing::new([0x42; MASTER_LEN]), 1).expect("the fixed test master key derives")
}
