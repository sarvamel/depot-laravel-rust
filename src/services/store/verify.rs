use std::fs;

use crate::error::{IoContext, Result};

use super::{Depot, VerifyReport};

impl Depot {
    /// Verifies every record file: the name authenticates, the value decrypts,
    /// and the file sits in the shard its name names.
    ///
    /// # Errors
    ///
    /// Returns an error only when the root cannot be scanned. Unreadable records
    /// are reported in the returned [`VerifyReport`].
    pub fn verify(&self) -> Result<VerifyReport> {
        let mut report = VerifyReport::default();

        for entry in self.scan()? {
            let outcome = entry.canonical.and_then(|canonical| self.read_canonical(&canonical));

            match outcome {
                Ok(()) => report.records += 1,
                Err(error) => {
                    report.unreadable += 1;
                    report.errors.push(format!("{}: {error}", entry.path.display()));
                }
            }
        }

        Ok(report)
    }

    fn read_canonical(&self, canonical: &str) -> Result<()> {
        let path = self.path_for(canonical)?;
        let bytes = fs::read(&path).at(&path)?;

        self.decrypt(&path, canonical, &bytes).map(|_| ())
    }
}
