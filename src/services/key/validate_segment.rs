use crate::error::{Error, Result};

use super::MAX_SEGMENT_BYTES;

/// Validates one segment of a canonical key.
pub(crate) fn validate_segment(segment: &str) -> Result<()> {
    if segment.is_empty() {
        return Err(Error::InvalidKey("a key segment is empty".into()));
    }

    if segment.len() > MAX_SEGMENT_BYTES {
        return Err(Error::InvalidKey(format!(
            "the segment {segment:?} is {} bytes, above the {MAX_SEGMENT_BYTES} byte limit",
            segment.len()
        )));
    }

    if !segment
        .bytes()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_' || byte == b'-')
    {
        return Err(Error::InvalidKey(format!(
            "the segment {segment:?} may only contain lowercase letters, digits, '_' and '-'"
        )));
    }

    Ok(())
}
