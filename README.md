# xraylib-rs

Rust bindings for [xraylib](https://github.com/tschoonj/xraylib), the C library
by Tom Schoonjans for interactions of X-rays with matter — cross sections
(photoelectric, Rayleigh, Compton, total), fluorescence line energies and
yields, absorption-edge energies, atomic form factors, refractive indices, and
NIST/compound fundamental parameters.

The xraylib C sources are vendored into `xraylib-sys` and compiled into a single
static library, linked directly into the Rust binary via FFI. **All data tables
are pre-baked into a committed C source** (`vendor/generated/xrayglob_inline.c`,
produced once by xraylib's own `prdata` generator), so the crate is
self-contained: it builds with a single native compile — no host
code-generation step, so it cross-compiles and publishes to crates.io — and
needs no runtime data directory, `XRAYLIB_DIR`, or external executable/shared
library.

## Crates

| Crate | Description |
|---|---|
| [`xraylib-sys`](crates/xraylib-sys) | Raw `bindgen`-generated FFI + the C build (`cc`). |
| [`xraylib`](crates/xraylib) | Safe wrapper: `Result`-based errors, idiomatic functions, shell/line constants. |

## Quick start

```toml
[dependencies]
xraylib = "0.1"
```

```rust
use xraylib::consts;

// Atomic weight of iron (Z = 26)
let w = xraylib::atomic_weight(26)?;            // 55.845 g/mol

// Cu total mass attenuation cross section at 10 keV
let cs = xraylib::cs_total(29, 10.0)?;          // cm²/g

// Fe Kα1 emission line and K absorption edge
let ka1 = xraylib::line_energy(26, consts::KA1_LINE)?;  // ≈ 6.40 keV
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
git clone https://github.com/physwkim/xraylib-rs
cd xraylib-rs
cargo test --workspace
```

The xraylib C sources are vendored under `crates/xraylib-sys/vendor/` and built
directly, so a normal build needs no git submodule. The submodule at the
workspace root is only used to regenerate the vendored sources when bumping the
xraylib version (`crates/xraylib-sys/regenerate-vendor.sh`).

Requirements: a C compiler (the build uses the `cc` crate) and `libclang` for
`bindgen`. No BLAS/LAPACK or Fortran toolchain is needed.

## Coverage

The safe wrapper covers all 120 public xraylib functions — atomic
weights/densities, the cm²/g and barn/atom cross sections (including the Kissel
cascade variants), differential and polarized scattering, atomic form and
anomalous scattering factors, Compton profiles, fluorescence line/shell and edge
energies, fluorescence and Auger yields, Coster–Kronig probabilities, the
compound-parser (`*_CP`) and NIST databases, radionuclides, crystal diffraction,
and refractive indices. The complete raw C API is also re-exported from
`xraylib-sys`.

## License

The Rust wrapper code is dual-licensed under [MIT](LICENSE-MIT) or
[Apache-2.0](LICENSE-APACHE), at your option.

xraylib itself — vendored into `xraylib-sys` and therefore part of the published
crate — is copyright Bruno Golosio, Antonio Brunetti, Manuel Sanchez del Rio,
Tom Schoonjans, and Teemu Ikonen, distributed under a BSD-3-Clause license. Its
license is kept verbatim at
[`crates/xraylib-sys/vendor/LICENSE-xraylib.txt`](crates/xraylib-sys/vendor/LICENSE-xraylib.txt).
