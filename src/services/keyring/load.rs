use std::{fs, path::Path};

use crate::error::{Error, IoContext, Result};

use super::{KDF, KeyringFile, VERSION};

const MIN_M_COST: u32 = 8;
const MAX_M_COST: u32 = 1_048_576;
const MAX_T_COST: u32 = 16;
const MAX_P_COST: u32 = 8;

/// Reads and validates a keyring file.
pub(crate) fn load(path: &Path) -> Result<KeyringFile> {
    let bytes = fs::read(path).at(path)?;
    let file: KeyringFile = serde_json::from_slice(&bytes)
        .map_err(|error| Error::Keyring(format!("cannot parse {}: {error}", path.display())))?;

    if file.version != VERSION {
        return Err(Error::Keyring(format!("unsupported keyring version {}", file.version)));
    }

    if file.kdf != KDF {
        return Err(Error::Keyring(format!(
            "unsupported key derivation function {:?}",
            file.kdf
        )));
    }

    validate_params(file.m_cost, file.t_cost, file.p_cost)?;

    if file.key_id == 0 {
        return Err(Error::Keyring("the key id is zero".into()));
    }

    // Decode both fields now so a provider sees a well-formed file.
    let _ = file.salt()?;
    let _ = file.wrapped_master()?;

    Ok(file)
}

fn validate_params(m_cost: u32, t_cost: u32, p_cost: u32) -> Result<()> {
    if !(MIN_M_COST..=MAX_M_COST).contains(&m_cost) {
        return Err(Error::Keyring(format!(
            "the memory cost {m_cost} is outside {MIN_M_COST}..={MAX_M_COST}"
        )));
    }

    if !(1..=MAX_T_COST).contains(&t_cost) {
        return Err(Error::Keyring(format!(
            "the time cost {t_cost} is outside 1..={MAX_T_COST}"
        )));
    }

    if !(1..=MAX_P_COST).contains(&p_cost) {
        return Err(Error::Keyring(format!(
            "the parallelism {p_cost} is outside 1..={MAX_P_COST}"
        )));
    }

    Ok(())
}
