use crate::error::{Error, Result};

use super::validate_segment::validate_segment;
use super::{MAX_DEPTH, MAX_KEY_BYTES};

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
