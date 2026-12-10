use std::fs;

use crate::error::{Error, Result};
use crate::services::{envelope, key};

use super::{Depot, MAX_RECORD_BYTES};

impl Depot {
    pub(crate) fn get_bytes(&self, canonical: &str) -> Result<Option<Vec<u8>>> {
        key::validate_key(canonical)?;

        let path = self.path_for(canonical)?;

        match fs::read(&path) {
            Ok(bytes) => {
                if bytes.len() > envelope::OVERHEAD + MAX_RECORD_BYTES {
                    return Err(Error::RecordTooLarge {
                        size: bytes.len(),
                        max: MAX_RECORD_BYTES,
                    });
                }

                self.decrypt(&path, canonical, &bytes).map(Some)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(source) => Err(Error::Io { path, source }),
        }
    }
}
