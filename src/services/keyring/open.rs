use std::path::Path;

use crate::error::Result;
use crate::services::key_provider::PassphraseKeyProvider;

use super::{Keys, open_with::open_with};

/// Opens an existing keyring with a passphrase.
pub(crate) fn open(root: &Path, passphrase: &str) -> Result<Keys> {
    open_with(root, &PassphraseKeyProvider::new(passphrase))
}
