# xraylib-rs

Rust bindings for [xraylib](https://github.com/tschoonj/xraylib), the C library
by Tom Schoonjans for interactions of X-rays with matter — cross sections
(photoelectric, Rayleigh, Compton, total), fluorescence line energies and
yields, absorption-edge energies, atomic form factors, refractive indices, and
NIST/compound fundamental parameters.

The xraylib C sources are compiled into a single static library and linked
directly into the Rust binary via FFI. **All data tables are baked into the
library at build time** (via xraylib's own `prdata` code generator), so there is
no runtime data directory or `XRAYLIB_DIR` dependency — and no external
executable or shared library to ship.

## Crates

| Crate | Description |
|---|---|
| [`xraylib-sys`](crates/xraylib-sys) | Raw `bindgen`-generated FFI + the C build (`cc`). |
| [`xraylib`](crates/xraylib) | Safe wrapper: `Result`-based errors, idiomatic functions, shell/line constants. |

## Quick start

```toml
[dependencies]
xraylib = { git = "https://github.com/physwkim/xraylib-rs" }
```

```rust
use xraylib::consts;

// Atomic weight of iron (Z = 26)
let w = xraylib::atomic_weight(26)?;            // 55.845 g/mol

// Cu total mass attenuation cross section at 10 keV
let cs = xraylib::cs_total(29, 10.0)?;          // cm²/g

// Fe Kα1 emission line and K absorption edge
let ka1 = xraylib::line_energy(26, consts::KL3_LINE)?;  // ≈ 6.40 keV
let edge = xraylib::edge_energy(26, consts::K_SHELL)?;  // ≈ 7.11 keV

// Symbol ⇄ atomic number
assert_eq!(xraylib::symbol_to_atomic_number("Fe")?, 26);
assert_eq!(xraylib::atomic_number_to_symbol(26)?, "Fe");
# Ok::<(), xraylib::Error>(())
```

Every xraylib routine reports failure through an `xrl_error` out-parameter; this
crate maps that to [`Result`], returning [`xraylib::Error`] (with a typed
[`ErrorCode`](crates/xraylib/src/lib.rs) and message) on failure.

## Building

```sh
git clone --recurse-submodules https://github.com/physwkim/xraylib-rs
cd xraylib-rs
cargo test --workspace
```

If you cloned without `--recurse-submodules`:

```sh
git submodule update --init
```

Requirements: a C compiler (the build uses the `cc` crate) and `libclang` for
`bindgen`. No BLAS/LAPACK or Fortran toolchain is needed.

## Coverage

The current safe wrapper exposes a representative subset of xraylib's ~99
functions — atomic weights/densities, the cm²/g and barn/atom cross sections,
fluorescence line and edge energies, fluorescence yields, jump factors, and
symbol/Z conversion. The full C API is available in `xraylib-sys` and additional
safe wrappers follow the same `Result`-returning pattern.

## License

The Rust wrapper code is dual-licensed under [MIT](LICENSE-MIT) or
[Apache-2.0](LICENSE-APACHE), at your option.

xraylib itself (the `xraylib/` submodule) is copyright Tom Schoonjans and
contributors, distributed under a BSD-3-Clause license. See
[`xraylib/Copyright.txt`](https://github.com/tschoonj/xraylib) for full terms.
