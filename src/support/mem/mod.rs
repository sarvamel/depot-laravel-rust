//! Secret material held in locked memory.
#![allow(unsafe_code)]

mod harden_process;
mod secret;

pub(crate) use harden_process::harden_process;
pub(crate) use secret::Secret;
