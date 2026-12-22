#!/usr/bin/env bash
# Cross-build real Windows (.exe/.dll) artifacts for lanela.
# Requires: x86_64-pc-windows-gnu Rust std + mingw-w64, plus a glibc host
# compiler for build scripts (a Debian gcc in this proot).
set -euo pipefail
cd "$(dirname "$0")/.."

OUT="dist/windows"
TARGET="x86_64-pc-windows-gnu"
mkdir -p "$OUT"

# The standard toolchain lives in an isolated rustup home; the default
# Termux rustc cannot consume official Windows std artifacts.
export RUSTUP_HOME="${RUSTUP_HOME:-/root/.rustup-win}"
export CARGO_HOME="${CARGO_HOME:-/root/.cargo-win}"
export PATH="$CARGO_HOME/bin:$PATH"

if ! rustup target list --installed | grep -qx "$TARGET"; then
  echo "[windows] installing $TARGET"
  rustup target add "$TARGET"
fi

if ! command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1; then
  echo "[windows] mingw-w64 linker missing" >&2
  exit 1
fi

# Host build scripts must link against glibc's libgcc_s.
HOST_CC="${HOST_CC:-/usr/bin/gcc}"
if command -v "$HOST_CC" >/dev/null 2>&1; then
  export CC="$HOST_CC"
fi

echo "[windows] building $TARGET"
cargo build --release --target "$TARGET" \
  -p lanela-2d-demo -p lanela-3d-demo -p lanela-scene-demo \
  -p lanela-snake-demo -p lanela-breakout-demo -p lanela-visual-novel-demo -p lanela-raytrace-demo -p lanela-capi

DIR="target/$TARGET/release"
cp "$DIR/lanela-2d-demo.exe" "$OUT/"
cp "$DIR/lanela-3d-demo.exe" "$OUT/"
cp "$DIR/lanela-scene-demo.exe" "$OUT/"
cp "$DIR/lanela-snake-demo.exe" "$OUT/"
cp "$DIR/lanela-breakout-demo.exe" "$OUT/"
cp "$DIR/lanela-visual-novel-demo.exe" "$OUT/"
cp "$DIR/lanela-raytrace-demo.exe" "$OUT/"
cp "$DIR/lanela_capi.dll" "$OUT/"
cp "$DIR/lanela_capi.lib" "$OUT/" 2>/dev/null || true
cp include/lanela.h "$OUT/"

for f in "$OUT"/*.exe "$OUT"/*.dll; do
  printf "[windows] %s: " "$(basename "$f")"
  od -An -tx1 -N2 "$f" | tr -d ' \n'
  echo " (PE MZ)"
done
echo "[windows] artifacts in $OUT/"
