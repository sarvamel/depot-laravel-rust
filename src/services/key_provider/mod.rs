//! Where the master key comes from.

mod passphrase_key_provider;
mod provider;

pub use passphrase_key_provider::PassphraseKeyProvider;
pub use provider::KeyProvider;
