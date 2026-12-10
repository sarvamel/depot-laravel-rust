use crate::error::{Error, Result};

pub(super) fn shard_of(name: &str) -> Result<&str> {
    name.get(..2)
        .ok_or_else(|| Error::Record("the encrypted name is shorter than its shard".into()))
}
