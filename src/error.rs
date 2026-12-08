use laravel::errors::Status;

/// The greeting name was present but empty.
#[derive(Debug, thiserror::Error, Status)]
#[error("The greeting name can't be empty.")]
#[status(422)]
pub struct EmptyName;
