use zeroize::Zeroizing;

use crate::Error;

pub(super) fn read_env(name: &str) -> laravel::Result<Zeroizing<String>> {
    let value = std::env::var(name).map_err(|_| Error::MissingPassphrase)?;

    if value.is_empty() {
        return Err(Error::MissingPassphrase.into());
    }

    Ok(Zeroizing::new(value))
}
