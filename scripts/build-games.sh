#!/usr/bin/env bash
# Build every lanela game for every platform this host can target.
#
#   Linux   -> dist/linux/*.deb            (scripts/package-linux.sh)
#   Windows -> dist/windows/*.exe          (scripts/build-windows.sh, mingw)
#   Android -> dist/android/*.apk + game binaries (scripts/build-android-apk.sh)
#   macOS/iOS -> dist/apple/               (scripts/build-apple.sh)
#              Apple targets require a Mac with Xcode; on Linux this step
#              is skipped here and covered by .github/workflows/build-apple.yml
#              on a macos-latest runner instead.
set -euo pipefail
cd "$(dirname "$0")/.."

echo "=== [games] Linux (.deb) ==="
./scripts/package-linux.sh

echo "=== [games] Windows (.exe) ==="
./scripts/build-windows.sh

echo "=== [games] Android (APK + arm64 game binaries) ==="
./scripts/build-android-apk.sh

if [ "$(uname -s)" = "Darwin" ]; then
  echo "=== [games] macOS / iOS ==="
  ./scripts/build-apple.sh
else
  echo "=== [games] macOS / iOS: skipped on $(uname -s) ==="
  echo "[games] Build them on a Mac (./scripts/build-apple.sh) or via the"
  echo "[games] GitHub Actions workflow .github/workflows/build-apple.yml (macos-latest)."
fi

echo "=== [games] artifacts ==="
find dist -type f \( -name '*.deb' -o -name '*.exe' -o -name '*.dll' -o -name '*.apk' -o -name '*-android' -o -path 'dist/apple/*' \) | sort
