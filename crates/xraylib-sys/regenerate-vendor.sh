#!/usr/bin/env bash
# Regenerate crates/xraylib-sys/vendor/ from the xraylib git submodule.
#
# This bakes the upstream C sources and data tables into the crate so it is
# fully self-contained and publishable to crates.io (the submodule is NOT
# included in a `cargo package` archive).
#
# What it produces:
#   vendor/src/        all upstream src/*.c and src/*.h
#   vendor/include/    all upstream include/*.h (public headers)
#   vendor/generated/xrayglob_inline.c
#                      the 42 MB of data/*.dat tables baked into one C source
#                      by xraylib's own `prdata` generator (pr_data.c), so the
#                      built library needs no runtime data directory
#   vendor/LICENSE-xraylib.txt   upstream BSD-3-Clause license
#
# Run this only when bumping the vendored xraylib version. The normal build
# (build.rs) consumes vendor/ and never touches the submodule.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"
xrl="$root/xraylib"
vendor="$here/vendor"

if [ ! -f "$xrl/src/xraylib-aux.c" ]; then
    echo "error: xraylib submodule sources missing at $xrl/src" >&2
    echo "       run: git submodule update --init" >&2
    exit 1
fi

# Sources compiled into the host `prdata` generator. Mirrors xraylib's
# src/meson.build: shared_sources + the file-loading data path + pr_data.c.
prdata_sources=(
    atomicweight.c auger_trans.c coskron.c cross_sections.c
    crystal_diffraction.c fi.c fii.c fluor_yield.c radrate.c scattering.c
    splint.c xraylib-aux.c xraylib-error.c xrayvars.c
    xrayglob.c xrayfiles.c xrf_cross_sections_aux-private.c pr_data.c
)

echo "==> resetting $vendor"
rm -rf "$vendor"
mkdir -p "$vendor/src" "$vendor/include" "$vendor/generated"

echo "==> copying upstream sources"
cp "$xrl"/src/*.c "$xrl"/src/*.h "$vendor/src/"
cp "$xrl"/include/*.h "$vendor/include/"
cp "$xrl/license_all.txt" "$vendor/LICENSE-xraylib.txt"

echo "==> baking data tables into generated/xrayglob_inline.c via prdata"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# Minimal config.h matching build.rs (the C sources #include it unconditionally).
cat > "$tmp/config.h" <<'CFG'
#ifndef XRAYLIB_RS_CONFIG_H
#define XRAYLIB_RS_CONFIG_H
#define PACKAGE_TARNAME "xraylib"
#define PACKAGE_VERSION "4.2.1"
#define VERSION "4.2.1"
#ifndef XRL_EXTERN
#define XRL_EXTERN extern
#endif
#define HAVE_STRDUP 1
#define HAVE_STRNDUP 1
#endif
CFG

cc_bin="${CC:-cc}"
srcs=()
for f in "${prdata_sources[@]}"; do srcs+=("$xrl/src/$f"); done

"$cc_bin" -O2 -w -DHAVE_CONFIG_H -D_GNU_SOURCE \
    -I"$tmp" -I"$xrl/src" -I"$xrl/include" -I"$xrl" \
    "${srcs[@]}" -o "$tmp/prdata"

"$tmp/prdata" "$xrl" "$vendor/generated/xrayglob_inline.c"

if [ ! -s "$vendor/generated/xrayglob_inline.c" ]; then
    echo "error: prdata did not produce xrayglob_inline.c" >&2
    exit 1
fi

echo "==> done"
du -sh "$vendor"
echo "vendored xraylib at: $(git -C "$xrl" describe --tags --always 2>/dev/null || echo unknown)"
