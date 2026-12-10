//! Key validation and deterministic name encryption.

mod key_for_name;
mod name_for;
mod siv_cipher;
mod validate_key;
mod validate_segment;

pub(super) const MAX_KEY_BYTES: usize = 128;
pub(super) const MAX_SEGMENT_BYTES: usize = 64;
pub(super) const MAX_DEPTH: usize = 8;

pub(crate) use key_for_name::key_for_name;
pub(crate) use name_for::name_for;
pub(crate) use validate_key::validate_key;
pub(crate) use validate_segment::validate_segment;
