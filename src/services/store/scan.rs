use std::{fs, path::PathBuf};

use crate::error::{Error, IoContext, Result};
use crate::services::key;

use super::Depot;

pub(super) struct ScanEntry {
    pub(super) path: PathBuf,
    pub(super) canonical: Result<String>,
}

impl Depot {
    pub(super) fn scan(&self) -> Result<Vec<ScanEntry>> {
        let mut entries = Vec::new();

        let shards = fs::read_dir(&self.root).at(&self.root)?;

        for shard in shards {
            let shard = shard.at(&self.root)?;
            let shard_path = shard.path();

            if !shard.file_type().at(&shard_path)?.is_dir() {
                continue;
            }

            let shard_name = shard.file_name().to_string_lossy().into_owned();

            if shard_name == ".depot" || shard_name.len() != 2 {
                continue;
            }

            let files = fs::read_dir(&shard_path).at(&shard_path)?;

            for file in files {
                let file = file.at(&shard_path)?;
                let path = file.path();

                if !file.file_type().at(&path)?.is_file() {
                    continue;
                }

                let file_name = file.file_name().to_string_lossy().into_owned();
                let Some(name) = file_name.strip_suffix(".enc") else {
                    continue;
                };

                if !name.starts_with(shard_name.as_str()) {
                    entries.push(ScanEntry {
                        path,
                        canonical: Err(Error::Record(format!(
                            "the record name {name:?} does not match shard {shard_name:?}"
                        ))),
                    });

                    continue;
                }

                entries.push(ScanEntry {
                    path,
                    canonical: key::key_for_name(self.keys.siv(), name),
                });
            }
        }

        entries.sort_by(|left, right| left.path.cmp(&right.path));

        Ok(entries)
    }
}
