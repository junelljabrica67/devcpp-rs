#!/usr/bin/env bash
# Build the Dev-C++ Rust release: an AppImage plus a standalone source copy
# in release/devcpp-v<major>/. Any failure aborts without leaving a partial
# release folder.
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT"

VERSION="$(awk '
    /^\[package\]/ { in_pkg = 1; next }
    /^\[/ { in_pkg = 0 }
    in_pkg && $1 == "version" {
        gsub(/["[:space:]]/, "", $3)
        print $3
        exit
    }
' Cargo.toml)"
if [[ -z "$VERSION" || ! "$VERSION" =~ ^[0-9]+(\.[0-9]+)*$ ]]; then
    echo "error: could not read a valid version from Cargo.toml" >&2
    exit 1
fi
MAJOR="${VERSION%%.*}"
APPIMAGE_NAME="DevCpp-v${VERSION}-x86_64.AppImage"
RELEASE_ROOT="$ROOT/release"
FINAL_DIR="$RELEASE_ROOT/devcpp-v${VERSION}"
STAGE_DIR="$RELEASE_ROOT/.devcpp-v${VERSION}.stage.$$"
BACKUP_DIR="$RELEASE_ROOT/.devcpp-v${VERSION}.old.$$"
WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/devcpp-package.XXXXXX")"
BACKUP_ACTIVE=0

cleanup() {
    local status=$?
    trap - EXIT
    rm -rf "$WORK_DIR" "$STAGE_DIR"
    if [[ "$BACKUP_ACTIVE" == 1 && -e "$BACKUP_DIR" ]]; then
        if [[ ! -e "$FINAL_DIR" ]]; then
            mv "$BACKUP_DIR" "$FINAL_DIR" || true
        else
            rm -rf "$BACKUP_DIR" || true
        fi
    fi
    exit "$status"
}
trap cleanup EXIT INT TERM

echo "Building DevCpp-RS v${VERSION} (release)..."
cargo build --release

BIN="$ROOT/target/release/devcpp"
if [[ ! -x "$BIN" ]]; then
    echo "error: release binary not found at $BIN" >&2
    exit 1
fi

# appimagetool comes from the linuxdeploy AppImage. It is not stored in the
# repository, so download it once when it is missing.
LINUXDEPLOY_URL="https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-x86_64.AppImage"
if [[ ! -x "$ROOT/linuxdeploy-x86_64.AppImage" ]]; then
    echo "linuxdeploy-x86_64.AppImage not found; downloading it..."
    if command -v curl >/dev/null; then
        curl -fL -o "$ROOT/linuxdeploy-x86_64.AppImage" "$LINUXDEPLOY_URL"
    elif command -v wget >/dev/null; then
        wget -O "$ROOT/linuxdeploy-x86_64.AppImage" "$LINUXDEPLOY_URL"
    else
        echo "error: install curl or wget, or download $LINUXDEPLOY_URL yourself" >&2
        exit 1
    fi
    chmod +x "$ROOT/linuxdeploy-x86_64.AppImage"
fi

# Extract appimagetool and its tools from the linuxdeploy AppImage.
mkdir -p "$WORK_DIR/tools"
(
    cd "$WORK_DIR/tools"
    "$ROOT/linuxdeploy-x86_64.AppImage" --appimage-extract \
        'plugins/linuxdeploy-plugin-appimage/appimagetool-prefix/usr/bin/*' >/dev/null
)
TOOLS_BIN="$WORK_DIR/tools/squashfs-root/plugins/linuxdeploy-plugin-appimage/appimagetool-prefix/usr/bin"
if [[ ! -x "$TOOLS_BIN/appimagetool" || ! -x "$TOOLS_BIN/mksquashfs" ]]; then
    echo "error: failed to extract appimagetool tools from linuxdeploy-x86_64.AppImage" >&2
    exit 1
fi

# Assemble a fresh AppDir recipe using the newly built binary.
APPDIR="$WORK_DIR/AppDir"
mkdir -p "$APPDIR/usr/bin" \
         "$APPDIR/usr/share/applications" \
         "$APPDIR/usr/share/icons/hicolor/16x16/apps"
install -m 0755 "$BIN" "$APPDIR/usr/bin/devcpp"
install -m 0644 "$ROOT/devcpp.desktop" "$APPDIR/usr/share/applications/devcpp.desktop"
install -m 0644 "$ROOT/devcpp.png" "$APPDIR/usr/share/icons/hicolor/16x16/apps/devcpp.png"
ln -s usr/bin/devcpp "$APPDIR/AppRun"
ln -s usr/share/applications/devcpp.desktop "$APPDIR/devcpp.desktop"
ln -s usr/share/icons/hicolor/16x16/apps/devcpp.png "$APPDIR/devcpp.png"
ln -s devcpp.png "$APPDIR/.DirIcon"

echo "Building ${APPIMAGE_NAME}..."
if ! PATH="$TOOLS_BIN:$PATH" ARCH=x86_64 "$TOOLS_BIN/appimagetool" \
        --no-appstream "$APPDIR" "$WORK_DIR/$APPIMAGE_NAME" >"$WORK_DIR/appimagetool.log" 2>&1; then
    cat "$WORK_DIR/appimagetool.log" >&2
    echo "error: appimagetool failed" >&2
    exit 1
fi
if [[ ! -s "$WORK_DIR/$APPIMAGE_NAME" ]]; then
    echo "error: AppImage was not created" >&2
    exit 1
fi

# Stage the complete release in a hidden directory, then swap it into place.
mkdir -p "$RELEASE_ROOT" "$STAGE_DIR/source"
install -m 0755 "$WORK_DIR/$APPIMAGE_NAME" "$STAGE_DIR/$APPIMAGE_NAME"

copy_source() {
    local item="$1"
    if [[ -e "$item" ]]; then
        cp -a -- "$item" "$STAGE_DIR/source/"
    fi
}
for file in Cargo.toml Cargo.lock README.md LICENSE COPYING.txt package.sh \
            devcpp.desktop devcpp.png .gitignore; do
    copy_source "$file"
done
for asset in src icons AppDir; do
    copy_source "$asset"
done
chmod +x "$STAGE_DIR/source/package.sh"

cat > "$STAGE_DIR/README.txt" <<README
DevCpp-RS v${VERSION}
====================================

Run the AppImage:
  ./${APPIMAGE_NAME}
  ./${APPIMAGE_NAME} path/to/project.dev
  ./${APPIMAGE_NAME} path/to/file.cpp

Build from source:
  cd source
  cargo build --release
  ./target/release/devcpp
  ./package.sh          # rebuilds the AppImage and release folder

Configuration:
  Settings are stored in ~/.config/devcpp-rs/settings
  Theme settings (colors, Autocomplete and Tabs) are stored in
  ~/.config/devcpp-rs/theme.json

Features:
  - A reusable custom color picker with live preview, RGB/HSV
    sliders, numeric color values, synced #RRGGBB hex input, old/new
    comparison and a persisted 16-slot custom-color palette.
  - Editor Options > Autocomplete: popup colors, per-kind colors
    (function, variable, keyword, class/struct, macro), popup font
    family/size, trigger prefix length, delay, visible item limit,
    case sensitivity and Tab/Enter acceptance, with a live preview that
    updates the real popup without restarting.
  - Editor Options > Tabs: tab bar/active/inactive/hover colors,
    active-tab indicator color/position/thickness (1-6 px), modified
    indicator, close-button colors and visibility, with a live preview.
  - ~/.config/devcpp-rs/theme.json with Save theme as..., Load
    theme and Reset to defaults, plus a default dark theme matching
    Dev-C++ 5.11.
  - Reproducible package.sh producing this AppImage and a
    standalone source copy that builds with cargo build --release.
  - Clickable code folding for { ... } blocks from the gutter, with
    Toggle Fold / Fold All / Unfold All menu commands and shortcuts.
README

if [[ -e "$FINAL_DIR" ]]; then
    mv "$FINAL_DIR" "$BACKUP_DIR"
    BACKUP_ACTIVE=1
fi
if ! mv "$STAGE_DIR" "$FINAL_DIR"; then
    echo "error: could not move staged release into $FINAL_DIR" >&2
    exit 1
fi
BACKUP_ACTIVE=0
rm -rf "$BACKUP_DIR"

echo
echo "Release folder: $FINAL_DIR"
echo "Files:"
find "$FINAL_DIR" -maxdepth 2 -mindepth 1 -printf '  %P\n' | sort
