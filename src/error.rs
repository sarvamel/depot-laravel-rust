use std::path::PathBuf;

/// An error from the depot store.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A key or collection prefix is not valid.
    #[error("invalid key: {0}")]
    InvalidKey(String),

    /// A filesystem operation failed.
    #[error("filesystem error at {path}: {source}")]
    Io {
        /// The path involved in the failed operation.
        path: PathBuf,
        /// The underlying error.
        #[source]
        source: std::io::Error,
    },

    /// A stored value could not be encoded or decoded as JSON.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    /// A keyring file is missing, malformed, or cannot be opened.
    #[error("keyring error: {0}")]
    Keyring(String),

    /// The passphrase did not open the keyring.
    #[error("the passphrase is incorrect")]
    WrongPassphrase,

    /// The two passphrases differ.
    #[error("the passphrases do not match")]
    PassphraseMismatch,

    /// No runtime passphrase is configured.
    #[error("DEPOT_PASSPHRASE is not set and no passphrase was supplied")]
    MissingPassphrase,

    /// The store is already initialized.
    #[error("the depot store is already initialized at {0}")]
    AlreadyInitialized(PathBuf),

    /// The store has not been initialized.
    #[error("the depot store is not initialized at {0}")]
    NotInitialized(PathBuf),

    /// A record file is malformed.
    #[error("record error: {0}")]
    Record(String),

    /// A value is larger than the configured limit.
    #[error("record is {size} bytes, above the {max} byte limit")]
    RecordTooLarge {
        /// The serialized size of the value.
        size: usize,
        /// The configured limit.
        max: usize,
    },

    /// Cryptographic protection failed.
    #[error("cryptographic error: {0}")]
    Crypto(String),

    /// A blocking storage task failed to run.
    #[error("storage task failed: {0}")]
    Task(String),

    /// Verification found at least one unreadable record.
    #[error("verification failed for {0} record(s)")]
    VerificationFailed(usize),
}

/// A result whose error is [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

pub(crate) trait IoContext<T> {
    fn at(self, path: impl Into<PathBuf>) -> Result<T>;
}

impl<T> IoContext<T> for std::io::Result<T> {
    fn at(self, path: impl Into<PathBuf>) -> Result<T> {
        self.map_err(|source| Error::Io {
            path: path.into(),
            source,
        })
    }
}
