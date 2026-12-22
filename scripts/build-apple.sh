#!/usr/bin/env bash
# Build lanela for Apple platforms (macOS / iOS).
#
# IMPORTANT: Apple binaries must be built on a macOS host with Xcode.
# Cross-compiling from Linux is not possible: the Apple SDK is licensed and
# only distributed with Xcode, and signing/notarization requires Apple tools.
set -euo pipefail
cd "$(dirname "$0")/.."

if [ "$(uname -s)" != "Darwin" ]; then
  echo "[apple] This script must run on macOS with Xcode installed." >&2
  echo "        Linux cannot produce macOS/iOS binaries (SDK + codesigning)." >&2
  echo "        Use a Mac, or a macOS CI runner (e.g. GitHub Actions macos-latest)." >&2
  exit 1
fi

OUT="dist/apple"
mkdir -p "$OUT"

echo "[apple] building macOS (aarch64-apple-darwin)"
cargo build --release --target aarch64-apple-darwin \
  -p lanela-2d-demo -p lanela-3d-demo -p lanela-scene-demo \
  -p lanela-snake-demo -p lanela-breakout-demo -p lanela-visual-novel-demo -p lanela-raytrace-demo -p lanela-capi
cp target/aarch64-apple-darwin/release/lanela-2d-demo "$OUT/" 2>/dev/null || true
cp target/aarch64-apple-darwin/release/lanela-3d-demo "$OUT/" 2>/dev/null || true
cp target/aarch64-apple-darwin/release/lanela-scene-demo "$OUT/" 2>/dev/null || true
cp target/aarch64-apple-darwin/release/lanela-snake-demo "$OUT/" 2>/dev/null || true
cp target/aarch64-apple-darwin/release/lanela-breakout-demo "$OUT/" 2>/dev/null || true
cp target/aarch64-apple-darwin/release/lanela-visual-novel-demo "$OUT/" 2>/dev/null || true
cp target/aarch64-apple-darwin/release/lanela-raytrace-demo "$OUT/" 2>/dev/null || true
cp target/aarch64-apple-darwin/release/liblanela_capi.dylib "$OUT/" 2>/dev/null || true

echo "[apple] building iOS (aarch64-apple-ios)"
cargo build --release --target aarch64-apple-ios -p lanela-capi

# Optional: create a .app bundle for macOS demos.
APP="$OUT/lanela-2d-demo.app/Contents"
mkdir -p "$APP/MacOS" "$APP/Resources"
cp target/aarch64-apple-darwin/release/lanela-2d-demo "$APP/MacOS/lanela-2d-demo"
cat > "$APP/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key><string>lanela-2d-demo</string>
  <key>CFBundleIdentifier</key><string>local.lanela.demo2d</string>
  <key>CFBundleName</key><string>lanela 2D Demo</string>
  <key>CFBundleVersion</key><string>0.1.0</string>
</dict></plist>
EOF

# Sign with: codesign --force --deep --sign - "$OUT/lanela-2d-demo.app"
echo "[apple] artifacts in $OUT/ (sign/notarize on the Mac before distribution)"
