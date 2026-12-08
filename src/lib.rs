//! An encrypted, flat-file record store for Laravel for Rust.
//!
//! The store keeps one encrypted file per record and needs no database driver.
//! A passphrase opens a keyring once at application startup; record contents
//! use X25519, HKDF-SHA256, and ChaCha20-Poly1305, and record names use
//! AES-SIV so the same key always maps to the same file.
//!
//! ```no_run
//! use depot_laravel::Depot;
//!
//! # fn main() -> depot_laravel::Result<()> {
//! let depot = Depot::create("storage/app/database/depot", "a long passphrase")?;
//! # Ok(())
//! # }
//! ```
//!
//! Register [`DepotServiceProvider`] to read `DEPOT_PATH` and
//! `DEPOT_PASSPHRASE` at startup and to enable the `depot:*` commands.

mod collection;
mod config;
mod console;
mod envelope;
mod error;
mod fsutil;
mod key;
mod key_provider;
mod keyring;
mod mem;
mod provider;
mod store;

pub use collection::Collection;
pub use config::DepotConfig;
pub use error::{Error, Result};
pub use key_provider::{KeyProvider, PassphraseKeyProvider};
pub use provider::DepotServiceProvider;
pub use store::{Depot, MAX_RECORD_BYTES, VerifyReport};
