//! The passphrase-sealed master key and the subkeys derived from it.

mod create;
mod derive_kek;
mod exists;
mod keyring_file;
mod keyring_path;
mod keys;
mod load;
mod open;
mod open_with;
mod rewrap;
mod unwrap_master;
mod wrap_master;

pub(crate) const VERSION: u8 = 1;
pub(crate) const KDF: &str = "argon2id";
pub(crate) const SALT_LEN: usize = 16;
pub(crate) const MASTER_LEN: usize = 32;
pub(crate) const SIV_KEY_LEN: usize = 64;
pub(crate) const PRIVATE_KEY_LEN: usize = 32;
pub(crate) const WRAP_NONCE_LEN: usize = 12;
pub(crate) const WRAP_AAD: &[u8] = b"depot-keyring-v1";
pub(crate) const ARGON2_M_COST: u32 = 19_456;
pub(crate) const ARGON2_T_COST: u32 = 2;
pub(crate) const ARGON2_P_COST: u32 = 1;

pub(crate) use create::create;
pub(crate) use derive_kek::derive_kek;
pub(crate) use exists::exists;
pub(crate) use keyring_file::KeyringFile;
pub(crate) use keys::Keys;
#[cfg(test)]
pub(crate) use keys::test_keys;
pub(crate) use load::load;
pub(crate) use open_with::open_with;
pub(crate) use rewrap::rewrap;
pub(crate) use unwrap_master::unwrap_master;
