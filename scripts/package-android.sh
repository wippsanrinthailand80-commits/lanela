#!/usr/bin/env bash
# Build Android native libraries (liblanela_capi.so) for every Android ABI
# whose Rust std is installed, and stage them into an Android project.
set -euo pipefail
cd "$(dirname "$0")/.."

OUT="dist/android"
JNI_LIBS="android/app/src/main/jniLibs"
mkdir -p "$OUT" "$JNI_LIBS"

# Map Rust triple -> Android ABI directory name.
declare -A ABIS=(
  [aarch64-linux-android]="arm64-v8a"
  [armv7-linux-androideabi]="armeabi-v7a"
  [i686-linux-android]="x86"
  [x86_64-linux-android]="x86_64"
)

SYSROOT="$(rustc --print sysroot)"
BUILT=0
for triple in "${!ABIS[@]}"; do
  if ! ls "$SYSROOT/lib/rustlib/$triple/lib/libstd"*.rlib >/dev/null 2>&1; then
    echo "[android] skipping $triple (stdlib not installed)"
    continue
  fi
  echo "[android] building $triple"
  cargo build -p lanela-capi --release --target "$triple"
  abi="${ABIS[$triple]}"
  mkdir -p "$JNI_LIBS/$abi"
  cp "target/$triple/release/liblanela_capi.so" "$JNI_LIBS/$abi/"
  cp "target/$triple/release/liblanela_capi.so" "$OUT/liblanela_capi_$abi.so"
  BUILT=$((BUILT + 1))
done

if [ "$BUILT" -eq 0 ]; then
  echo "[android] no Android stdlibs available — install targets first" >&2
  exit 1
fi

mkdir -p android/app/src/main/cpp
cp include/lanela.h android/app/src/main/cpp/lanela.h
echo "[android] staged $BUILT ABI(s) into $JNI_LIBS"
echo "[android] native libs also in $OUT/"
