#!/usr/bin/env bash
# Build a signed Android APK for lanela, without Gradle.
# Requires: Termux-provided Android SDK + JDK, Rust Android target, clang.
set -euo pipefail
cd "$(dirname "$0")/.."

SDK="${ANDROID_SDK_ROOT:-/data/data/com.termux/files/home/android-sdk}"
BT="$SDK/build-tools/35.0.0"
ANDROID_JAR="$SDK/platforms/android-24/android.jar"
JNI_INC="$(dirname "$(readlink -f "$(command -v javac)")")/../include"
TRIPLE="aarch64-linux-android"
ABI="arm64-v8a"
WORK="build/apk"
OUT="dist/android"
mkdir -p "$WORK/jniLibs/$ABI" "$WORK/classes" "$WORK/dex" "$OUT"

# 1. Engine native library via Rust (C ABI).
echo "[apk] building Rust C ABI ($TRIPLE)"
cargo build -p lanela-capi --release --target "$TRIPLE"

# 1b. The games themselves, compiled for Android (arm64 PIE binaries,
#     staged next to the APK; the APK below hosts the engine demo UI).
echo "[apk] building games ($TRIPLE)"
cargo build --release --target "$TRIPLE" \
  -p lanela-2d-demo -p lanela-3d-demo -p lanela-scene-demo \
  -p lanela-snake-demo -p lanela-breakout-demo -p lanela-visual-novel-demo -p lanela-raytrace-demo
for game in lanela-2d-demo lanela-3d-demo lanela-scene-demo lanela-snake-demo lanela-breakout-demo lanela-visual-novel-demo lanela-raytrace-demo; do
  cp "target/$TRIPLE/release/$game" "$OUT/$game-android"
  echo "[apk] staged $OUT/$game-android"
done

# 2. JNI bridge shared library.
echo "[apk] building JNI bridge"
clang -target aarch64-linux-android24 -shared -fPIC \
  -I"$JNI_INC" -I"$JNI_INC/linux" -Iinclude \
  android/app/src/main/cpp/lanela_jni.c \
  -L"target/$TRIPLE/release" -llanela_capi \
  -o "$WORK/jniLibs/$ABI/liblanela_jni.so"

# 3. Java -> class -> dex.
echo "[apk] compiling Java / dex"
javac -source 8 -target 8 -Xlint:-options -bootclasspath "$ANDROID_JAR" \
  -d "$WORK/classes" android/app/src/main/java/com/lanela/demo/MainActivity.java
termux-bridge run "$BT/d8" --lib "$ANDROID_JAR" --output "$WORK/dex" \
  "$WORK/classes/com/lanela/demo/MainActivity.class"

# 4. Binary AndroidManifest.xml (aapt2 in this SDK is x86_64, so generate AXML).
python3 scripts/tools/build_axml.py "$WORK/AndroidManifest.xml"

# 5. Assemble unsigned APK with Python zipfile.
echo "[apk] assembling APK"
python3 - "$WORK" "$TRIPLE" "$ABI" <<'PY'
import sys, os, zipfile, struct
work, triple, abi = sys.argv[1], sys.argv[2], sys.argv[3]
out = "build/lanela-demo-unsigned.apk"

def add_aligned(z, path, name, align=4):
    data = open(path, "rb").read()
    info = zipfile.ZipInfo(name)
    info.compress_type = zipfile.ZIP_STORED  # native libs must be uncompressed
    info.external_attr = 0o644 << 16
    # Pad the extra field so the file data starts at a 4-byte boundary.
    pos = z.fp.tell()  # actual local-header offset
    base = pos + 30 + len(name.encode("utf-8"))
    r = base % align
    if r:
        extra_len = align - r
        if extra_len < 4:
            extra_len += align  # keep a valid 4-byte extra header
        info.extra = struct.pack("<HH", 0xD935, extra_len - 4) + b"\x00" * (extra_len - 4)
    z.writestr(info, data)

with zipfile.ZipFile(out, "w") as z:
    z.write(f"{work}/AndroidManifest.xml", "AndroidManifest.xml", compress_type=zipfile.ZIP_DEFLATED)
    z.write(f"{work}/dex/classes.dex", "classes.dex", compress_type=zipfile.ZIP_DEFLATED)
    add_aligned(z, f"target/{triple}/release/liblanela_capi.so", f"lib/{abi}/liblanela_capi.so")
    for so in os.listdir(f"{work}/jniLibs/{abi}"):
        add_aligned(z, f"{work}/jniLibs/{abi}/{so}", f"lib/{abi}/{so}")
print("[apk] unsigned:", out)
PY

# 6. Debug keystore + sign.
if [ ! -f build/debug.keystore ]; then
  echo "[apk] generating debug keystore"
  termux-bridge run keytool -genkeypair -keystore build/debug.keystore \
    -storepass android -keypass android -alias androiddebugkey \
    -dname "CN=lanela debug, OU=dev, O=lanela, L=NA, ST=NA, C=US" \
    -keyalg RSA -keysize 2048 -validity 10000 >/dev/null 2>&1
fi

echo "[apk] signing"
termux-bridge run "$BT/apksigner" sign \
  --ks build/debug.keystore --ks-key-alias androiddebugkey \
  --ks-pass pass:android --key-pass pass:android \
  --out "$OUT/lanela-demo.apk" build/lanela-demo-unsigned.apk

termux-bridge run "$BT/apksigner" verify "$OUT/lanela-demo.apk"
echo "[apk] wrote $OUT/lanela-demo.apk"
