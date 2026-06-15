//! Build script for `xraylib-sys`.
//!
//! Compiles the vendored xraylib C sources (git submodule at `../../xraylib`)
//! into a single static library `libxrl.a` and links it into the Rust binary,
//! then runs `bindgen` over `include/xraylib.h` to generate the raw FFI bindings.
//!
//! The build mirrors xraylib's own `src/meson.build` exactly:
//!
//! 1. Generate a minimal `config.h` (the C sources `#include "config.h"`
//!    unconditionally).
//! 2. Compile a *host* `prdata` code generator from the file-loading sources
//!    (`xrayglob.c` + `xrayfiles.c` + …), then run it once to bake every
//!    `data/*.dat` table into a generated `xrayglob_inline.c`. This is what
//!    makes the resulting library self-contained with no runtime data
//!    directory or `XRAYLIB_DIR` dependency.
//! 3. Compile the final library from the shared sources + the generated
//!    `xrayglob_inline.c` + the inline (`xrayfiles_inline.c`) variant — never
//!    the file-loading `xrayfiles.c`/`xrayglob.c`.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Sources compiled into BOTH the host `prdata` generator and the final library.
/// Mirrors `shared_sources` in xraylib `src/meson.build` (headers omitted).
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

/// Extra sources for the host `prdata` generator only (file-loading data path).
/// Mirrors the additions in `libprdata_sources` + `prdata_sources`.
const PRDATA_EXTRA: &[&str] = &[
    "xrayglob.c",
    "xrayfiles.c",
    "xrf_cross_sections_aux-private.c",
    "pr_data.c",
];

/// Extra sources for the final library only (beyond shared + generated inline).
/// Mirrors the additions in `libxrl_sources`. Note this uses `xrayfiles_inline.c`
/// (no-op init over baked-in data) instead of the file-loading `xrayfiles.c`.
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

    let xraylib_root = manifest_dir.join("../../xraylib");
    let xraylib_root = xraylib_root.canonicalize().unwrap_or_else(|_| {
        panic!(
            "xraylib-sys: submodule not found at {}.\n\
             Run `git submodule update --init` in the workspace root.",
            xraylib_root.display()
        )
    });
    let src = xraylib_root.join("src");
    let include = xraylib_root.join("include");

    if !src.join("xraylib-aux.c").exists() {
        panic!(
            "xraylib-sys: xraylib sources missing at {}.\n\
             Run `git submodule update --init` in the workspace root.",
            src.display()
        );
    }

    // 1. Generate config.h ----------------------------------------------------
    let config_h = out_dir.join("config.h");
    write_config_h(&config_h);

    // Include dirs used for every C compilation (mirror meson `extra_include_dirs`
    // plus OUT_DIR where our generated config.h lives).
    let includes = [
        out_dir.clone(),
        src.clone(),
        include.clone(),
        xraylib_root.clone(),
    ];

    // 2. Generate xrayglob_inline.c via the host prdata generator -------------
    let inline_c = out_dir.join("xrayglob_inline.c");
    generate_inline_data(&src, &xraylib_root, &includes, &out_dir, &inline_c);

    // 3. Compile the final static library -------------------------------------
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

    // 4. Generate Rust FFI bindings -------------------------------------------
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

    // 5. Rerun triggers -------------------------------------------------------
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", src.display());
    println!("cargo:rerun-if-changed={}", include.display());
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

/// Compile and run xraylib's `prdata` code generator on the host, baking every
/// `data/*.dat` table into `inline_c` (`xrayglob_inline.c`).
///
/// `prdata <xraylib_root> <output.c>` reads `<xraylib_root>/data/*.dat` and
/// writes a C source defining the data globals with the tables inlined.
fn generate_inline_data(
    src: &Path,
    xraylib_root: &Path,
    includes: &[PathBuf],
    out_dir: &Path,
    inline_c: &Path,
) {
    // The generator must run on the *host*; use the host C compiler.
    let compiler = cc::Build::new().get_compiler();
    let cc_path = compiler.path().to_path_buf();

    let exe_name = if cfg!(target_os = "windows") {
        "prdata.exe"
    } else {
        "prdata"
    };
    let prdata_exe = out_dir.join(exe_name);

    let mut cmd = Command::new(&cc_path);
    cmd.arg("-O2").arg("-w");
    cmd.arg("-DHAVE_CONFIG_H").arg("-D_GNU_SOURCE");
    for inc in includes {
        cmd.arg(format!("-I{}", inc.display()));
    }
    for f in SHARED_SOURCES.iter().chain(PRDATA_EXTRA.iter()) {
        cmd.arg(src.join(f));
    }
    cmd.arg("-o").arg(&prdata_exe);

    let status = cmd
        .status()
        .expect("xraylib-sys: failed to invoke C compiler for prdata");
    if !status.success() {
        panic!("xraylib-sys: failed to compile prdata generator");
    }

    let status = Command::new(&prdata_exe)
        .arg(xraylib_root)
        .arg(inline_c)
        .status()
        .expect("xraylib-sys: failed to run prdata generator");
    if !status.success() {
        panic!("xraylib-sys: prdata generator exited with failure");
    }
    if !inline_c.exists() {
        panic!("xraylib-sys: prdata did not produce {}", inline_c.display());
    }
}
