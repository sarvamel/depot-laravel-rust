/// The result of [`Depot::verify`](crate::Depot::verify).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct VerifyReport {
    /// The number of records that decrypted.
    pub records: usize,
    /// The number of records that failed.
    pub unreadable: usize,
    /// One message per unreadable record.
    pub errors: Vec<String>,
}

impl VerifyReport {
    /// Returns whether every record decrypted.
    pub fn is_ok(&self) -> bool {
        self.unreadable == 0
    }
}
