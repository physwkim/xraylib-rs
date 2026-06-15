# xraylib-sys

Raw, unsafe FFI bindings to [xraylib](https://github.com/tschoonj/xraylib).

The build script compiles the vendored xraylib C sources (git submodule) into a
single static library `libxrl.a` — baking every `data/*.dat` table in via
xraylib's `prdata` generator so the result is self-contained — and runs
`bindgen` over `include/xraylib.h` to produce the declarations.

Prefer the safe [`xraylib`](https://crates.io/crates/xraylib) crate. Every
function here is `unsafe`: most take an `xrl_error **error` out-parameter that
must be checked, and string-returning functions allocate memory that must be
released with `xrlFree`.

Requirements: a C compiler (`cc` crate) and `libclang` (`bindgen`).

Licensed under MIT OR Apache-2.0. xraylib itself is BSD-3-Clause
(© Tom Schoonjans and contributors).
