//! Build script for `xraylib-sys`.
//!
//! Compiles the vendored xraylib C sources (in `vendor/`) into a single static
//! library `libxrl.a`, links it, then runs `bindgen` over
//! `vendor/include/xraylib.h` to generate the raw FFI bindings.
//!
//! The data tables (`data/*.dat` upstream, 42 MB) are NOT read at build time.
//! They are baked once into `vendor/generated/xrayglob_inline.c` by
//! `regenerate-vendor.sh` and committed, so:
//!
//!   * the crate is self-contained and publishable to crates.io (the upstream
//!     git submodule is not part of a `cargo package` archive), and
//!   * the build is a single native compile with no host code-generation step,
//!     so it cross-compiles.
//!
//! The resulting library is also self-contained at run time: with the data
//! baked in there is no runtime data directory or `XRAYLIB_DIR` dependency.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Shared sources from xraylib's `src/meson.build` `shared_sources` (the
/// file-loading data path and `pr_data.c` are excluded: the data is pre-baked).
const SHARED_SOURCES: &[&str] = &[
    "atomicweight.c",
    "auger_trans.c",
    "coskron.c",
    "cross_sections.c",
    "crystal_diffraction.c",
    "fi.c",
    "fii.c",
    "fluor_yield.c",
    "radrate.c",
    "scattering.c",
    "splint.c",
    "xraylib-aux.c",
    "xraylib-error.c",
    "xrayvars.c",
];

/// Final-library sources beyond the shared set and the generated inline data.
/// Mirrors the additions in `libxrl_sources`; uses `xrayfiles_inline.c` (no-op
/// init over the baked-in data) instead of the file-loading `xrayfiles.c`.
const LIBXRL_EXTRA: &[&str] = &[
    "atomiclevelwidth.c",
    "comptonprofiles.c",
    "cs_barns.c",
    "cs_cp.c",
    "cs_line.c",
    "densities.c",
    "edges.c",
    "fluor_lines.c",
    "jump.c",
    "kissel_pe.c",
    "polarized.c",
    "refractive_indices.c",
    "xrayfiles_inline.c",
    "xraylib-nist-compounds.c",
    "xraylib-parser.c",
    "xraylib-radionuclides.c",
    "xrf_cross_sections_aux.c",
];

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());

    let vendor = manifest_dir.join("vendor");
    let src = vendor.join("src");
    let include = vendor.join("include");
    let inline_c = vendor.join("generated/xrayglob_inline.c");

    if !src.join("xraylib-aux.c").exists() || !inline_c.exists() {
        panic!(
            "xraylib-sys: vendored sources missing under {}.\n\
             Run crates/xraylib-sys/regenerate-vendor.sh (needs the xraylib submodule).",
            vendor.display()
        );
    }

    // 1. Generate config.h (the C sources `#include "config.h"` unconditionally).
    let config_h = out_dir.join("config.h");
    write_config_h(&config_h);

    let includes = [out_dir.clone(), src.clone(), include.clone()];

    // 2. Compile the final static library from the shared + library sources and
    //    the pre-baked data (`xrayglob_inline.c`). No host code-generation step.
    let mut build = cc::Build::new();
    build.warnings(false);
    for inc in &includes {
        build.include(inc);
    }
    build.define("HAVE_CONFIG_H", None);
    build.define("_GNU_SOURCE", None);
    for f in SHARED_SOURCES {
        build.file(src.join(f));
    }
    for f in LIBXRL_EXTRA {
        build.file(src.join(f));
    }
    build.file(&inline_c);
    // Emits `cargo:rustc-link-lib=static=xrl` and the search path automatically.
    build.compile("xrl");

    // 3. Generate Rust FFI bindings.
    let header = include.join("xraylib.h");
    let bindings = bindgen::Builder::default()
        .header(header.to_string_lossy())
        .clang_arg(format!("-I{}", include.display()))
        // Keep only declarations that live in xraylib's own headers; drop libc noise.
        .allowlist_file(".*xraylib.*")
        // Emit every #define constant as a signed integer so shell ids (0,1,…)
        // and line ids (-1,-2,…) share one type that matches the i32 the safe
        // wrapper functions take.
        .default_macro_constant_type(bindgen::MacroTypeVariation::Signed)
        .layout_tests(false)
        .generate()
        .expect("xraylib-sys: bindgen failed to generate bindings");
    bindings
        .write_to_file(out_dir.join("bindings.rs"))
        .expect("xraylib-sys: failed to write bindings.rs");

    // 4. Rerun triggers.
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", src.display());
    println!("cargo:rerun-if-changed={}", include.display());
    println!("cargo:rerun-if-changed={}", inline_c.display());
    // Expose the upstream xraylib version to dependents.
    println!("cargo:VERSION=4.2.1");
}

/// Write a minimal `config.h`. The xraylib C sources `#include "config.h"`
/// unconditionally; only `VERSION`/`PACKAGE_*` and the `strdup`/`strndup`
/// feature macros are actually consumed.
fn write_config_h(path: &Path) {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let mut cfg = String::new();
    cfg.push_str("#ifndef XRAYLIB_RS_CONFIG_H\n#define XRAYLIB_RS_CONFIG_H\n");
    cfg.push_str("#define PACKAGE_TARNAME \"xraylib\"\n");
    cfg.push_str("#define PACKAGE_VERSION \"4.2.1\"\n");
    cfg.push_str("#define VERSION \"4.2.1\"\n");
    // The C sources reach the public-API headers without going through
    // `xraylib.h` (which has its own fallback), so XRL_EXTERN must be defined
    // here. Plain `extern` is correct for a statically linked library.
    cfg.push_str("#ifndef XRL_EXTERN\n#define XRL_EXTERN extern\n#endif\n");
    if target_os == "windows" {
        // MSVC/mingw: `_strdup`, no `strndup` (source has a portable fallback).
        cfg.push_str("#define HAVE__STRDUP 1\n");
    } else {
        cfg.push_str("#define HAVE_STRDUP 1\n");
        cfg.push_str("#define HAVE_STRNDUP 1\n");
    }
    cfg.push_str("#endif\n");
    fs::write(path, cfg).expect("xraylib-sys: failed to write config.h");
}
