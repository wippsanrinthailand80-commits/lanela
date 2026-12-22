#!/usr/bin/env bash
# Build a Linux .deb package containing the lanela demos and C library.
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="${LANELA_VERSION:-0.1.0}"
ARCH="$(dpkg --print-architecture)"
OUT="dist/linux"
PKG="$OUT/lanela_${VERSION}_${ARCH}"

echo "[linux] building release binaries"
cargo build --release -p lanela-2d-demo -p lanela-3d-demo -p lanela-scene-demo \
  -p lanela-snake-demo -p lanela-breakout-demo -p lanela-visual-novel-demo -p lanela-raytrace-demo -p lanela-capi

rm -rf "$PKG"
mkdir -p "$PKG/DEBIAN" \
         "$PKG/usr/bin" \
         "$PKG/usr/lib/lanela" \
         "$PKG/usr/include" \
         "$PKG/usr/share/lanela/assets" \
         "$PKG/usr/share/doc/lanela" \
         "$PKG/usr/share/applications"

cp target/release/lanela-2d-demo "$PKG/usr/bin/lanela-2d-demo"
cp target/release/lanela-3d-demo "$PKG/usr/bin/lanela-3d-demo"
cp target/release/lanela-scene-demo "$PKG/usr/bin/lanela-scene-demo"
cp target/release/lanela-snake-demo "$PKG/usr/bin/lanela-snake-demo"
cp target/release/lanela-breakout-demo "$PKG/usr/bin/lanela-breakout-demo"
cp target/release/lanela-visual-novel-demo "$PKG/usr/bin/lanela-visual-novel-demo"
cp target/release/lanela-raytrace-demo "$PKG/usr/bin/lanela-raytrace-demo"
cp target/release/liblanela_capi.so "$PKG/usr/lib/lanela/"
cp include/lanela.h "$PKG/usr/include/"
cp demos/demo-2d/assets/demo.lnl "$PKG/usr/share/lanela/assets/"
cp demos/demo-scene/assets/level.lnl "$PKG/usr/share/lanela/assets/scene-level.lnl"
cp demos/breakout/assets/level.lnl "$PKG/usr/share/lanela/assets/breakout-level.lnl"
cp demos/visual-novel/assets/story.dlg "$PKG/usr/share/lanela/assets/story.dlg"
cp demos/demo-3d/assets/star.obj "$PKG/usr/share/lanela/assets/star.obj"
cp README.md "$PKG/usr/share/doc/lanela/README.md"

cat > "$PKG/DEBIAN/control" <<EOF
Package: lanela
Version: $VERSION
Section: games
Priority: optional
Architecture: $ARCH
Depends: libc6 (>= 2.28)
Maintainer: lanela Engine <maintainer@lanela.local>
Description: lanela modular game engine demo suite
 lanela is a modular game engine with a software 2D/3D renderer,
 UI system, .lnl scene files and a C ABI for C++ applications.
 This package contains the demo games, shared library and header.
EOF

cat > "$PKG/usr/share/applications/lanela-2d-demo.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=lanela 2D Demo
Comment=A lanela engine demo
Exec=lanela-2d-demo
Terminal=true
Categories=Game;
EOF

cat > "$PKG/usr/share/applications/lanela-3d-demo.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=lanela 3D Demo
Comment=A lanela engine demo
Exec=lanela-3d-demo
Terminal=true
Categories=Game;
EOF

cat > "$PKG/usr/share/applications/lanela-scene-demo.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=lanela Scene Demo
Comment=A playable level loaded from a .lnl scene file
Exec=lanela-scene-demo
Terminal=true
Categories=Game;
EOF

cat > "$PKG/usr/share/applications/lanela-snake-demo.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=lanela Snake
Comment=The classic snake game (arrows/WASD, P pauses, Space restarts)
Exec=lanela-snake-demo
Terminal=true
Categories=Game;
EOF

cat > "$PKG/usr/share/applications/lanela-breakout-demo.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=lanela Breakout
Comment=Break bricks from a .lnl level (mouse/arrows, Space launches)
Exec=lanela-breakout-demo
Terminal=true
Categories=Game;
EOF

cat > "$PKG/usr/share/applications/lanela-visual-novel-demo.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=lanela Visual Novel
Comment=A 2D visual novel with dialogue choices (Space advances, B backlog)
Exec=lanela-visual-novel-demo
Terminal=true
Categories=Game;
EOF

cat > "$PKG/usr/share/applications/lanela-raytrace-demo.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=lanela Ray Trace Demo
Comment=CPU ray-traced scene, FSR-upscaled from 160x100
Exec=lanela-raytrace-demo
Terminal=true
Categories=Game;
EOF

chmod 755 "$PKG/usr/bin/lanela-2d-demo" "$PKG/usr/bin/lanela-3d-demo" \
         "$PKG/usr/bin/lanela-scene-demo" "$PKG/usr/bin/lanela-snake-demo" \
         "$PKG/usr/bin/lanela-breakout-demo" "$PKG/usr/bin/lanela-visual-novel-demo" \
         "$PKG/usr/bin/lanela-raytrace-demo"
dpkg-deb --build "$PKG" "$OUT/lanela_${VERSION}_${ARCH}.deb"

echo "[linux] wrote $OUT/lanela_${VERSION}_${ARCH}.deb"
