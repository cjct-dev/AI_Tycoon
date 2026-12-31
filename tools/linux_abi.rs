//! Optional x86-64 compatibility for linking Rust's standard library against
//! Steam Runtime 2 without its SDK. On this target glibc 2.31 exports the two
//! 64-bit stat functions under their older names with one extra parameter.
//! See the x86-64 _STAT_VER_LINUX definition in glibc's x86/xstatver.h.
//! Only the final game executable in tools/linux_runtime.py links this file.
#![no_std]

#[cfg(not(all(
    target_arch = "x86_64",
    target_os = "linux",
    target_env = "gnu",
    target_pointer_width = "64"
)))]
compile_error!("Only for x86_64 GNU/Linux");

use core::ffi::{c_char, c_int, c_void};

const STAT_VER_LINUX: c_int = 1;

unsafe extern "C" {
    fn __xstat64(version: c_int, path: *const c_char, buf: *mut c_void) -> c_int;
    fn __fxstat64(version: c_int, fd: c_int, buf: *mut c_void) -> c_int;
}

#[unsafe(no_mangle)]
unsafe extern "C" fn __wrap_stat64(path: *const c_char, buf: *mut c_void) -> c_int {
    // SAFETY: The linker passes the original stat64 path and output pointer.
    // Version 1 selects the same native x86-64 layout and error convention.
    unsafe { __xstat64(STAT_VER_LINUX, path, buf) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn __wrap_fstat64(fd: c_int, buf: *mut c_void) -> c_int {
    // SAFETY: The descriptor and output pointer come directly from the
    // fstat64 caller, and the native version selects its exact buffer layout.
    unsafe { __fxstat64(STAT_VER_LINUX, fd, buf) }
}
