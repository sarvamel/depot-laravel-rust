//! Secret material held in locked memory.
#![allow(unsafe_code)]

use std::fmt;

use zeroize::Zeroize;

/// A fixed-size secret whose bytes are zeroed and unlocked when dropped.
///
/// The allocation is locked with `mlock` where the operating system supports it.
/// Locking is best effort: a host that cannot lock memory still keeps the
/// zero-on-drop behavior. Process-wide core-dump exclusion is requested by
/// [`harden_process`] instead, because per-allocation page advice needs an
/// aligned mapping that a boxed array does not provide.
pub(crate) struct Secret<const N: usize> {
    bytes: Box<[u8; N]>,
    locked: bool,
}

impl<const N: usize> Secret<N> {
    /// Copies `bytes` into locked memory. The caller's copy is not cleared.
    pub(crate) fn new(bytes: [u8; N]) -> Self {
        let boxed = Box::new(bytes);
        let locked = lock_memory(boxed.as_ptr(), N);

        Self { bytes: boxed, locked }
    }

    /// Returns the secret bytes.
    pub(crate) fn expose(&self) -> &[u8; N] {
        &self.bytes
    }
}

impl<const N: usize> Drop for Secret<N> {
    fn drop(&mut self) {
        self.bytes.as_mut().zeroize();

        if self.locked {
            unlock_memory(self.bytes.as_ptr(), N);
        }
    }
}

impl<const N: usize> fmt::Debug for Secret<N> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Secret([redacted])")
    }
}

/// Requests that the process stop producing core dumps and stop being traceable.
///
/// This is process-wide on Linux. It returns `false` when the platform has no
/// equivalent call or when the call fails.
pub(crate) fn harden_process() -> bool {
    #[cfg(target_os = "linux")]
    {
        // SAFETY: prctl is called with the documented PR_SET_DUMPABLE argument and
        // no pointer arguments. The call has no memory-safety preconditions.
        unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0) == 0 }
    }

    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

#[cfg(unix)]
fn lock_memory(pointer: *const u8, length: usize) -> bool {
    // SAFETY: pointer and length describe a live allocation owned by Secret.
    unsafe { libc::mlock(pointer.cast(), length) == 0 }
}

#[cfg(not(unix))]
fn lock_memory(_pointer: *const u8, _length: usize) -> bool {
    false
}

#[cfg(unix)]
fn unlock_memory(pointer: *const u8, length: usize) {
    // SAFETY: the allocation is still live and was locked with the same range.
    unsafe {
        libc::munlock(pointer.cast(), length);
    }
}

#[cfg(not(unix))]
fn unlock_memory(_pointer: *const u8, _length: usize) {}
