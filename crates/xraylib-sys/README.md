# xraylib-sys

Raw, unsafe FFI bindings to [xraylib](https://github.com/tschoonj/xraylib).

The build script compiles the vendored xraylib C sources (under `vendor/`) into
a single static library `libxrl.a` and runs `bindgen` over `xraylib.h` to
produce the declarations. The 42 MB of `data/*.dat` tables are pre-baked once
into `vendor/generated/xrayglob_inline.c` (by xraylib's own `prdata` generator),
so the crate is self-contained both at build time — a single native compile with
no host code-generation step, which cross-compiles and is publishable to
crates.io — and at run time, with no data directory or `XRAYLIB_DIR` dependency.

To bump the vendored xraylib version, run `regenerate-vendor.sh` (it needs the
upstream git submodule checked out at the workspace root) and commit the result.

Prefer the safe [`xraylib`](https://crates.io/crates/xraylib) crate. Every
function here is `unsafe`: most take an `xrl_error **error` out-parameter that
must be checked, and string-returning functions allocate memory that must be
released with `xrlFree`.

Requirements: a C compiler (`cc` crate) and `libclang` (`bindgen`).

The Rust code is licensed under MIT OR Apache-2.0. The bundled xraylib C sources
in `vendor/` (and therefore the published crate) are BSD-3-Clause
(© Bruno Golosio, Antonio Brunetti, Manuel Sanchez del Rio, Tom Schoonjans, and
Teemu Ikonen); their license is kept verbatim at `vendor/LICENSE-xraylib.txt`.
