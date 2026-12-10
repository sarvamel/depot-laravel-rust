//! The per-record envelope: X25519, HKDF-SHA256, and ChaCha20-Poly1305.

mod associated_data;
mod derive_content_key;
mod open;
mod seal;

/// The bytes a record envelope adds around the encrypted value.
pub(crate) const OVERHEAD: usize = HEADER_LEN + TAG_LEN;

pub(super) const MAGIC: &[u8; 6] = b"DEPOT1";
pub(super) const VERSION: u8 = 1;
pub(super) const ALG_X25519_CHACHA20_POLY1305: u8 = 1;
pub(super) const HEADER_LEN: usize = 6 + 1 + 1 + 2 + 32 + 12;
pub(super) const TAG_LEN: usize = 16;
pub(super) const NONCE_LEN: usize = 12;

pub(crate) use open::open;
pub(crate) use seal::seal;
