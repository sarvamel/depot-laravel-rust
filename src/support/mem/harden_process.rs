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
