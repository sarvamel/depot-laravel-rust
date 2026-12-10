use crate::error::Result;
use crate::services::key;

pub(super) fn canonical(name: &str, id: &str) -> Result<String> {
    key::validate_segment(name)?;
    key::validate_segment(id)?;

    Ok(format!("{name}/{id}"))
}
