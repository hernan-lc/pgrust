//! Thread-local errno access across the libc variants supported by pgrust.
//!
//! Rust's libc crate does not expose one platform-independent errno lvalue.
//! Keep the small amount of platform knowledge in this leaf crate rather than
//! repeating cfg-and-link-name pairs in every consumer.
#![no_std]

use core::ffi::c_int;

unsafe extern "C" {
    #[cfg(target_os = "android")]
    #[link_name = "__errno"]
    fn errno_location_raw() -> *mut c_int;
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd"))]
    #[link_name = "__error"]
    fn errno_location_raw() -> *mut c_int;
    #[cfg(not(any(
        target_os = "android",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd"
    )))]
    #[link_name = "__errno_location"]
    fn errno_location_raw() -> *mut c_int;
}

/// The calling thread's errno value.
#[inline]
pub fn errno() -> c_int {
    // SAFETY: the linked libc function returns the calling thread's valid
    // errno lvalue.
    unsafe { *errno_location_raw() }
}

/// Store `value` in the calling thread's errno slot.
#[inline]
pub fn set_errno(value: c_int) {
    // SAFETY: the linked libc function returns the calling thread's valid
    // errno lvalue.
    unsafe { *errno_location_raw() = value }
}

/// The calling thread's errno lvalue, for consumers that must preserve it
/// across a foreign call without a second platform abstraction.
///
/// # Safety
/// The returned pointer may be dereferenced only while the calling thread is
/// alive. It must not be stored for use by another thread.
#[inline]
pub unsafe fn errno_location() -> *mut c_int {
    // SAFETY: forwarded to the libc thread-local errno accessor.
    unsafe { errno_location_raw() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_errno() {
        let old = errno();
        set_errno(libc::EINVAL);
        assert_eq!(errno(), libc::EINVAL);
        set_errno(old);
    }
}
