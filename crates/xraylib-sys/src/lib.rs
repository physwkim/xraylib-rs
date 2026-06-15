//! Raw, unsafe FFI bindings to [xraylib](https://github.com/tschoonj/xraylib).
//!
//! These bindings are generated at build time by `bindgen` from
//! `xraylib/include/xraylib.h`, and the xraylib C sources are compiled and
//! linked statically (all data tables baked in — no runtime data directory).
//!
//! Prefer the safe [`xraylib`](https://docs.rs/xraylib) crate over this one.
//! Every function here is `unsafe`: most take an `xrl_error **error` out-param
//! that must be checked, and string-returning functions allocate memory that
//! must be released with [`xrlFree`].

#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
