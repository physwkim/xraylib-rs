//! Error type and internal FFI helpers shared by every wrapper module.

use std::ffi::{CStr, CString};
use std::fmt;
use std::os::raw::{c_char, c_void};

use crate::sys;

/// Error categories reported by xraylib (`xrl_error_code`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    /// Memory allocation failure.
    Memory,
    /// An invalid argument was passed to a routine.
    InvalidArgument,
    /// An I/O error occurred.
    Io,
    /// A type-conversion error occurred.
    Type,
    /// An unsupported feature was requested.
    Unsupported,
    /// An unexpected runtime error occurred.
    Runtime,
    /// An error code not known to this binding.
    Unknown(i32),
}

impl ErrorCode {
    fn from_raw(code: sys::xrl_error_code) -> Self {
        match code {
            sys::xrl_error_code_XRL_ERROR_MEMORY => ErrorCode::Memory,
            sys::xrl_error_code_XRL_ERROR_INVALID_ARGUMENT => ErrorCode::InvalidArgument,
            sys::xrl_error_code_XRL_ERROR_IO => ErrorCode::Io,
            sys::xrl_error_code_XRL_ERROR_TYPE => ErrorCode::Type,
            sys::xrl_error_code_XRL_ERROR_UNSUPPORTED => ErrorCode::Unsupported,
            sys::xrl_error_code_XRL_ERROR_RUNTIME => ErrorCode::Runtime,
            other => ErrorCode::Unknown(other as i32),
        }
    }
}

/// An error returned by an xraylib routine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// The xraylib error category.
    pub code: ErrorCode,
    /// Human-readable message from xraylib.
    pub message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "xraylib error ({:?}): {}", self.code, self.message)
    }
}

impl std::error::Error for Error {}

/// Convert an `(value, xrl_error*)` pair from an FFI call into a `Result`.
///
/// On success (`err` is null) returns `Ok(value)`. Otherwise takes ownership of
/// the `xrl_error`, copies its code/message, frees it, and returns `Err`.
///
/// # Safety
/// `err` must be null or a valid pointer produced by xraylib for this call.
pub(crate) unsafe fn check<T>(value: T, err: *mut sys::xrl_error) -> crate::Result<T> {
    if err.is_null() {
        return Ok(value);
    }
    let code = ErrorCode::from_raw(unsafe { (*err).code });
    let message = {
        let msg_ptr = unsafe { (*err).message };
        if msg_ptr.is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(msg_ptr) }
                .to_string_lossy()
                .into_owned()
        }
    };
    unsafe { sys::xrl_error_free(err) };
    Err(Error { code, message })
}

/// Convert a `&str` to a `CString`, mapping an interior NUL to an error.
pub(crate) fn cstring(s: &str) -> crate::Result<CString> {
    CString::new(s).map_err(|_| Error {
        code: ErrorCode::InvalidArgument,
        message: "string contains an interior NUL byte".to_string(),
    })
}

/// Build an error for the rare case where an FFI call signals failure (null
/// return or `0` status) without populating an `xrl_error`.
pub(crate) fn null_error(what: &str) -> Error {
    Error {
        code: ErrorCode::Runtime,
        message: format!("{what} failed without setting an error"),
    }
}

/// Combine an `xrl_error` check with an integer success/failure status
/// (`1` = success, `0` = failure), used by the few `int`-returning routines.
///
/// # Safety
/// `err` must satisfy the same contract as [`check`].
pub(crate) unsafe fn check_status(
    rc: i32,
    err: *mut sys::xrl_error,
    what: &str,
) -> crate::Result<()> {
    unsafe { check((), err)? };
    if rc == 0 {
        Err(null_error(what))
    } else {
        Ok(())
    }
}

/// Consume a NULL-terminated `char**` of length `n` allocated by xraylib,
/// returning owned `String`s and freeing every element plus the array via
/// `xrlFree`.
///
/// # Safety
/// `ptr` must be null or a `char**` of at least `n` valid entries owned by
/// xraylib's allocator.
pub(crate) unsafe fn take_string_list(ptr: *mut *mut c_char, n: i32) -> Vec<String> {
    if ptr.is_null() {
        return Vec::new();
    }
    let n = n.max(0) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let s = unsafe { *ptr.add(i) };
        if !s.is_null() {
            out.push(unsafe { CStr::from_ptr(s) }.to_string_lossy().into_owned());
            unsafe { sys::xrlFree(s as *mut c_void) };
        }
    }
    unsafe { sys::xrlFree(ptr as *mut c_void) };
    out
}

/// Copy a borrowed C `f64` array of length `n` into an owned `Vec`,
/// returning empty when null/zero-length (avoids forming a slice from null).
///
/// # Safety
/// `ptr` must be null or point to at least `n` `f64` values.
pub(crate) unsafe fn vec_f64(ptr: *const f64, n: usize) -> Vec<f64> {
    if ptr.is_null() || n == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr, n) }.to_vec()
    }
}

/// Copy a borrowed C `int` array of length `n` into an owned `Vec`.
///
/// # Safety
/// `ptr` must be null or point to at least `n` `c_int` values.
pub(crate) unsafe fn vec_i32(ptr: *const i32, n: usize) -> Vec<i32> {
    if ptr.is_null() || n == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr, n) }.to_vec()
    }
}

/// Copy a borrowed C string into an owned `String` (empty when null).
///
/// # Safety
/// `ptr` must be null or a valid NUL-terminated C string.
pub(crate) unsafe fn string_from(ptr: *const c_char) -> String {
    if ptr.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned()
    }
}
