#!/bin/sh
# Build Iago Academy.app for macOS.
#
# The bundle is deliberately simple: the release binary, an icon and an
# Info.plist. No network, no notarisation, no installer. The version comes from
# Cargo.toml so there is one place to change it.
#
# Usage:  native/desktop/tools/bundle-macos.sh [--open]
set -eu

if [ "$(uname -s)" != "Darwin" ]; then
    echo "This script only builds a macOS bundle; other systems build from source." >&2
    exit 1
fi

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
if [ -z "$version" ]; then
    echo "Could not read the version from Cargo.toml" >&2
    exit 1
fi

echo "Building Iago Academy $version"
cargo build --release

app="$root/dist/Iago Academy.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$root/target/release/iago-academy" "$app/Contents/MacOS/iago-academy"
chmod +x "$app/Contents/MacOS/iago-academy"

# Icon: the source PNG is committed, so a normal build never needs Python or
# Pillow. Regenerate it only when it is missing or when the mark changes:
#     python3 tools/make_icon.py      (needs Pillow)
source_icon="$root/assets/icon.png"
if [ ! -f "$source_icon" ]; then
    echo "Icon missing; regenerating it (this needs Pillow)" >&2
    python3 "$root/tools/make_icon.py"
fi
iconset="$root/dist/icon.iconset"
rm -rf "$iconset"
mkdir -p "$iconset"
for size in 16 32 64 128 256 512; do
    sips -z "$size" "$size" "$source_icon" \
        --out "$iconset/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -z "$double" "$double" "$source_icon" \
        --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/IagoAcademy.icns"
rm -rf "$iconset"

cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>Iago Academy</string>
    <key>CFBundleDisplayName</key>
    <string>Iago Academy</string>
    <key>CFBundleIdentifier</key>
    <string>net.honeybadgeruniverse.iago-academy</string>
    <key>CFBundleExecutable</key>
    <string>iago-academy</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>$version</string>
    <key>CFBundleVersion</key>
    <string>$version</string>
    <key>CFBundleIconFile</key>
    <string>IagoAcademy.icns</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.board-games</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSHumanReadableCopyright</key>
    <string>© 2025 Honey Badger Universe LLC. MIT licence.</string>
</dict>
</plist>
PLIST

plutil -lint "$app/Contents/Info.plist" >/dev/null
echo "Bundled: $app"

if [ "${1:-}" = "--open" ]; then
    open "$app"
fi
