//! Internal macros that generate the safe scalar wrappers, one per FFI
//! signature shape. Each entry maps a snake_case Rust name to its C name and
//! names the parameters for ergonomic signatures and docs.

/// `fn(z: i32) -> Result<f64>`
macro_rules! wrap_z {
    ($( $(#[$doc:meta])* $rust:ident => $c:ident ),* $(,)?) => {
        $(
            $(#[$doc])*
            pub fn $rust(z: i32) -> $crate::Result<f64> {
                let mut err: *mut $crate::sys::xrl_error = ::core::ptr::null_mut();
                let v = unsafe { $crate::sys::$c(z, &mut err) };
                unsafe { $crate::error::check(v, err) }
            }
        )*
    };
}

/// `fn(z: i32, <param>: f64) -> Result<f64>`
macro_rules! wrap_zd {
    ($( $(#[$doc:meta])* $rust:ident ( $p:ident ) => $c:ident ),* $(,)?) => {
        $(
            $(#[$doc])*
            pub fn $rust(z: i32, $p: f64) -> $crate::Result<f64> {
                let mut err: *mut $crate::sys::xrl_error = ::core::ptr::null_mut();
                let v = unsafe { $crate::sys::$c(z, $p, &mut err) };
                unsafe { $crate::error::check(v, err) }
            }
        )*
    };
}

/// `fn(z: i32, <param>: i32) -> Result<f64>`
macro_rules! wrap_zi {
    ($( $(#[$doc:meta])* $rust:ident ( $p:ident ) => $c:ident ),* $(,)?) => {
        $(
            $(#[$doc])*
            pub fn $rust(z: i32, $p: i32) -> $crate::Result<f64> {
                let mut err: *mut $crate::sys::xrl_error = ::core::ptr::null_mut();
                let v = unsafe { $crate::sys::$c(z, $p, &mut err) };
                unsafe { $crate::error::check(v, err) }
            }
        )*
    };
}

/// `fn(z: i32, <p1>: i32, <p2>: f64) -> Result<f64>`
macro_rules! wrap_zid {
    ($( $(#[$doc:meta])* $rust:ident ( $p1:ident, $p2:ident ) => $c:ident ),* $(,)?) => {
        $(
            $(#[$doc])*
            pub fn $rust(z: i32, $p1: i32, $p2: f64) -> $crate::Result<f64> {
                let mut err: *mut $crate::sys::xrl_error = ::core::ptr::null_mut();
                let v = unsafe { $crate::sys::$c(z, $p1, $p2, &mut err) };
                unsafe { $crate::error::check(v, err) }
            }
        )*
    };
}

/// `fn(z: i32, <p1>: f64, <p2>: f64) -> Result<f64>`
macro_rules! wrap_zdd {
    ($( $(#[$doc:meta])* $rust:ident ( $p1:ident, $p2:ident ) => $c:ident ),* $(,)?) => {
        $(
            $(#[$doc])*
            pub fn $rust(z: i32, $p1: f64, $p2: f64) -> $crate::Result<f64> {
                let mut err: *mut $crate::sys::xrl_error = ::core::ptr::null_mut();
                let v = unsafe { $crate::sys::$c(z, $p1, $p2, &mut err) };
                unsafe { $crate::error::check(v, err) }
            }
        )*
    };
}

/// `fn(z: i32, <p1>: f64, <p2>: f64, <p3>: f64) -> Result<f64>`
macro_rules! wrap_zddd {
    ($( $(#[$doc:meta])* $rust:ident ( $p1:ident, $p2:ident, $p3:ident ) => $c:ident ),* $(,)?) => {
        $(
            $(#[$doc])*
            pub fn $rust(z: i32, $p1: f64, $p2: f64, $p3: f64) -> $crate::Result<f64> {
                let mut err: *mut $crate::sys::xrl_error = ::core::ptr::null_mut();
                let v = unsafe { $crate::sys::$c(z, $p1, $p2, $p3, &mut err) };
                unsafe { $crate::error::check(v, err) }
            }
        )*
    };
}

/// `fn(<param>: f64) -> Result<f64>`
macro_rules! wrap_d {
    ($( $(#[$doc:meta])* $rust:ident ( $p:ident ) => $c:ident ),* $(,)?) => {
        $(
            $(#[$doc])*
            pub fn $rust($p: f64) -> $crate::Result<f64> {
                let mut err: *mut $crate::sys::xrl_error = ::core::ptr::null_mut();
                let v = unsafe { $crate::sys::$c($p, &mut err) };
                unsafe { $crate::error::check(v, err) }
            }
        )*
    };
}

/// `fn(<p1>: f64, <p2>: f64) -> Result<f64>`
macro_rules! wrap_dd {
    ($( $(#[$doc:meta])* $rust:ident ( $p1:ident, $p2:ident ) => $c:ident ),* $(,)?) => {
        $(
            $(#[$doc])*
            pub fn $rust($p1: f64, $p2: f64) -> $crate::Result<f64> {
                let mut err: *mut $crate::sys::xrl_error = ::core::ptr::null_mut();
                let v = unsafe { $crate::sys::$c($p1, $p2, &mut err) };
                unsafe { $crate::error::check(v, err) }
            }
        )*
    };
}

/// `fn(<p1>: f64, <p2>: f64, <p3>: f64) -> Result<f64>`
macro_rules! wrap_ddd {
    ($( $(#[$doc:meta])* $rust:ident ( $p1:ident, $p2:ident, $p3:ident ) => $c:ident ),* $(,)?) => {
        $(
            $(#[$doc])*
            pub fn $rust($p1: f64, $p2: f64, $p3: f64) -> $crate::Result<f64> {
                let mut err: *mut $crate::sys::xrl_error = ::core::ptr::null_mut();
                let v = unsafe { $crate::sys::$c($p1, $p2, $p3, &mut err) };
                unsafe { $crate::error::check(v, err) }
            }
        )*
    };
}

/// `fn(compound: &str, <param>: f64) -> Result<f64>` (compound-parser variant)
macro_rules! wrap_cp_d {
    ($( $(#[$doc:meta])* $rust:ident ( $p:ident ) => $c:ident ),* $(,)?) => {
        $(
            $(#[$doc])*
            pub fn $rust(compound: &str, $p: f64) -> $crate::Result<f64> {
                let s = $crate::error::cstring(compound)?;
                let mut err: *mut $crate::sys::xrl_error = ::core::ptr::null_mut();
                let v = unsafe { $crate::sys::$c(s.as_ptr(), $p, &mut err) };
                unsafe { $crate::error::check(v, err) }
            }
        )*
    };
}

/// `fn(compound: &str, <p1>: f64, <p2>: f64) -> Result<f64>`
macro_rules! wrap_cp_dd {
    ($( $(#[$doc:meta])* $rust:ident ( $p1:ident, $p2:ident ) => $c:ident ),* $(,)?) => {
        $(
            $(#[$doc])*
            pub fn $rust(compound: &str, $p1: f64, $p2: f64) -> $crate::Result<f64> {
                let s = $crate::error::cstring(compound)?;
                let mut err: *mut $crate::sys::xrl_error = ::core::ptr::null_mut();
                let v = unsafe { $crate::sys::$c(s.as_ptr(), $p1, $p2, &mut err) };
                unsafe { $crate::error::check(v, err) }
            }
        )*
    };
}

/// `fn(compound: &str, <p1>: f64, <p2>: f64, <p3>: f64) -> Result<f64>`
macro_rules! wrap_cp_ddd {
    ($( $(#[$doc:meta])* $rust:ident ( $p1:ident, $p2:ident, $p3:ident ) => $c:ident ),* $(,)?) => {
        $(
            $(#[$doc])*
            pub fn $rust(compound: &str, $p1: f64, $p2: f64, $p3: f64) -> $crate::Result<f64> {
                let s = $crate::error::cstring(compound)?;
                let mut err: *mut $crate::sys::xrl_error = ::core::ptr::null_mut();
                let v = unsafe { $crate::sys::$c(s.as_ptr(), $p1, $p2, $p3, &mut err) };
                unsafe { $crate::error::check(v, err) }
            }
        )*
    };
}
