#!/usr/bin/env bash
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
#
# CapStudio — Debian Package Creator (.deb)
# Flutter Linux bundles have a specific layout:
#   /opt/capstudio/capstudio       <- main executable (lowercase, Flutter convention)
#   /opt/capstudio/lib/            <- required shared libraries (must stay adjacent to binary)
#   /opt/capstudio/data/           <- Flutter assets and fonts
# A wrapper script at /usr/bin/capstudio sets LD_LIBRARY_PATH and launches the bundle.
set -euo pipefail

if [ "${1:-}" = "-h" ] || [ "${1:-}" = "--help" ]; then
    echo "Usage: ./create_deb.sh"
    echo ""
    echo "Packages the Flutter Linux release bundle into a Debian/Ubuntu .deb installer."
    exit 0
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ -f "$SCRIPT_DIR/../pubspec.yaml" ]; then
    PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
else
    PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
fi

if ! command -v dpkg-deb >/dev/null 2>&1; then
    echo "ERROR: dpkg-deb is required to package .deb on Linux." >&2
    exit 1
fi

BUNDLE_SRC="$PROJECT_ROOT/build/linux/x64/release/bundle"

# Extract version dynamically from pubspec.yaml
VERSION=$(grep '^version: ' "$PROJECT_ROOT/pubspec.yaml" | awk '{print $2}' | cut -d'+' -f1 | tr -d '\r')
if [ -z "$VERSION" ]; then
    echo "ERROR: Could not extract version from $PROJECT_ROOT/pubspec.yaml" >&2
    exit 1
fi

echo "================================================"
echo "  CapStudio Linux Debian Packager v$VERSION     "
echo "================================================"

# Step 1: Verify build exists
if [ ! -d "$BUNDLE_SRC" ]; then
    echo "ERROR: Build bundle not found at $BUNDLE_SRC" >&2
    echo "Run: flutter build linux --release" >&2
    exit 1
fi

# Step 2: Build directory tree using secure temporary directory
DEB_BUILD_DIR="$(mktemp -d /tmp/capstudio_deb.XXXXXX)"
trap 'rm -rf "$DEB_BUILD_DIR"' EXIT

echo "Preparing workspace..."
mkdir -p "$DEB_BUILD_DIR/opt/capstudio"
mkdir -p "$DEB_BUILD_DIR/usr/bin"
mkdir -p "$DEB_BUILD_DIR/usr/share/applications"
mkdir -p "$DEB_BUILD_DIR/usr/share/pixmaps"
mkdir -p "$DEB_BUILD_DIR/usr/share/metainfo"
mkdir -p "$DEB_BUILD_DIR/usr/share/mime/packages"
mkdir -p "$DEB_BUILD_DIR/usr/share/icons/hicolor/512x512/apps"
mkdir -p "$DEB_BUILD_DIR/DEBIAN"

# Step 3: Copy entire Flutter bundle to /opt/capstudio/
echo "Copying compiled release bundle..."
cp -r "$BUNDLE_SRC/." "$DEB_BUILD_DIR/opt/capstudio/"
if [ -f "$DEB_BUILD_DIR/opt/capstudio/CapStudio" ] && [ ! -f "$DEB_BUILD_DIR/opt/capstudio/capstudio" ]; then
    cp "$DEB_BUILD_DIR/opt/capstudio/CapStudio" "$DEB_BUILD_DIR/opt/capstudio/capstudio"
fi
[ -f "$DEB_BUILD_DIR/opt/capstudio/capstudio" ] && chmod +x "$DEB_BUILD_DIR/opt/capstudio/capstudio"
[ -f "$DEB_BUILD_DIR/opt/capstudio/CapStudio" ] && chmod +x "$DEB_BUILD_DIR/opt/capstudio/CapStudio"
if [ -d "$DEB_BUILD_DIR/opt/capstudio/bin" ]; then
    chmod +x "$DEB_BUILD_DIR/opt/capstudio/bin/"* 2>/dev/null || true
fi

# Step 4: /usr/bin/capstudio wrapper — sets LD_LIBRARY_PATH cleanly before exec
cat > "$DEB_BUILD_DIR/usr/bin/capstudio" << 'WRAPPER'
#!/bin/bash
INSTALL_DIR="/opt/capstudio"
export LD_LIBRARY_PATH="$INSTALL_DIR/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
if [ -x "$INSTALL_DIR/capstudio" ]; then
    exec "$INSTALL_DIR/capstudio" "$@"
else
    exec "$INSTALL_DIR/CapStudio" "$@"
fi
WRAPPER
chmod +x "$DEB_BUILD_DIR/usr/bin/capstudio"

# Step 5: Icons & Branding
if [ -f "$PROJECT_ROOT/assets/logo/logo.png" ]; then
    cp "$PROJECT_ROOT/assets/logo/logo.png" "$DEB_BUILD_DIR/usr/share/pixmaps/capstudio.png"
    cp "$PROJECT_ROOT/assets/logo/logo.png" "$DEB_BUILD_DIR/usr/share/icons/hicolor/512x512/apps/capstudio.png"
fi

# Step 6: AppStream Specification
if [ -f "$PROJECT_ROOT/linux/com.capstudio.app.metainfo.xml" ]; then
    cp "$PROJECT_ROOT/linux/com.capstudio.app.metainfo.xml" "$DEB_BUILD_DIR/usr/share/metainfo/com.capstudio.app.metainfo.xml"
fi

# Step 7: MIME Type Registration (.capstudio & .cappreset)
cat > "$DEB_BUILD_DIR/usr/share/mime/packages/capstudio.xml" << 'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-capstudio">
    <comment>CapStudio Project Bundle</comment>
    <glob pattern="*.capstudio"/>
    <icon name="capstudio"/>
  </mime-type>
  <mime-type type="application/x-cappreset">
    <comment>CapStudio Style Preset</comment>
    <glob pattern="*.cappreset"/>
    <icon name="capstudio"/>
  </mime-type>
</mime-info>
EOF

# Step 8: DEBIAN/control
echo "Generating control file..."
cat > "$DEB_BUILD_DIR/DEBIAN/control" << EOF
Package: capstudio
Version: $VERSION
Section: video
Priority: optional
Architecture: amd64
Maintainer: CapStudio Contributors <riseofjambudvipa@gmail.com>
Depends: libgtk-3-0, libgl1-mesa-glx | libgl1, libmpv1 | libmpv2
Homepage: https://github.com/riseofjambudvipa/CapStudio
Description: 100% Offline AI Caption Studio & Video Subtitle Editor
 Professional, 100% on-device, offline-first AI video caption editor
 and shorts clipping studio. Transcribe speech locally via Whisper AI,
 create animated karaoke subtitles, apply custom typography presets,
 and burn in captions with hardware acceleration.
EOF

# Step 9: DEBIAN/postinst & DEBIAN/postrm
cat > "$DEB_BUILD_DIR/DEBIAN/postinst" << 'EOF'
#!/bin/bash
chmod -R 755 /opt/capstudio
[ -f /opt/capstudio/capstudio ] && chmod +x /opt/capstudio/capstudio
[ -f /opt/capstudio/CapStudio ] && chmod +x /opt/capstudio/CapStudio
if [ -d /opt/capstudio/bin ]; then
    chmod +x /opt/capstudio/bin/* 2>/dev/null || true
fi
chmod +x /usr/bin/capstudio

# Update system desktop, icon and mime caches
if which update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications || true
fi
if which update-mime-database >/dev/null 2>&1; then
    update-mime-database /usr/share/mime || true
fi
if which gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
EOF
chmod 755 "$DEB_BUILD_DIR/DEBIAN/postinst"

cat > "$DEB_BUILD_DIR/DEBIAN/postrm" << 'EOF'
#!/bin/bash
if which update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications || true
fi
if which update-mime-database >/dev/null 2>&1; then
    update-mime-database /usr/share/mime || true
fi
if which gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
EOF
chmod 755 "$DEB_BUILD_DIR/DEBIAN/postrm"

# Step 10: .desktop launcher with comprehensive metadata
echo "Generating desktop entry..."
cat > "$DEB_BUILD_DIR/usr/share/applications/capstudio.desktop" << EOF
[Desktop Entry]
Version=1.0
Name=CapStudio
GenericName=AI Caption Studio & Video Subtitle Editor
Comment=100% offline AI video caption editor and shorts clipper
Exec=/usr/bin/capstudio %U
Icon=capstudio
Type=Application
Terminal=false
StartupNotify=true
StartupWMClass=capstudio
Categories=AudioVideo;Video;AudioVideoEditing;
Keywords=caption;subtitles;video;whisper;transcribe;ai;editor;karaoke;
MimeType=application/x-capstudio;application/x-cappreset;video/mp4;video/x-matroska;video/webm;video/avi;video/quicktime;
EOF

# Step 11: Build .deb
echo "Building .deb package..."
DEB_FILE="$PROJECT_ROOT/capstudio_${VERSION}_amd64.deb"
dpkg-deb --root-owner-group --build "$DEB_BUILD_DIR" "$DEB_FILE"

echo "================================================"
echo "Done: capstudio_${VERSION}_amd64.deb"
echo "Install: sudo dpkg -i capstudio_${VERSION}_amd64.deb"
echo "================================================"
