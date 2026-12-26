#!/bin/bash
# Builds target/mac/"Cat Cursor.app" for Apple Silicon and Intel, macOS 14 and later, and zips it for download.
set -euo pipefail
cd "$(dirname "$0")"
export MACOSX_DEPLOYMENT_TARGET=14.0
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
OUT=target/mac APP="target/mac/Cat Cursor.app"
rm -rf "$OUT"; mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$OUT/Cat.iconset"
for t in aarch64 x86_64; do cargo build --release --locked --target $t-apple-darwin; done
lipo -create target/{aarch64,x86_64}-apple-darwin/release/cat-cursor -output "$APP/Contents/MacOS/CatCursor"
for s in 16 32 128 256 512; do
  "$APP/Contents/MacOS/CatCursor" --icon "$OUT/Cat.iconset/icon_${s}x${s}.png" --size $s
  "$APP/Contents/MacOS/CatCursor" --icon "$OUT/Cat.iconset/icon_${s}x${s}@2x.png" --size $((s * 2))
done
iconutil -c icns -o "$APP/Contents/Resources/Cat.icns" "$OUT/Cat.iconset"; rm -r "$OUT/Cat.iconset"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>Cat Cursor</string>
    <key>CFBundleDisplayName</key><string>Cat Cursor</string>
    <key>CFBundleIdentifier</key><string>local.catcursor</string>
    <key>CFBundleExecutable</key><string>CatCursor</string>
    <key>CFBundleIconFile</key><string>Cat</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>$VERSION</string>
    <key>CFBundleVersion</key><string>$VERSION</string>
    <key>LSMinimumSystemVersion</key><string>14.0</string>
    <key>LSUIElement</key><true/>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
# Always the same name, so macOS remembers what it was allowed to do.
codesign --force --sign - -r='designated => identifier "local.catcursor"' "$APP"
ditto -c -k --keepParent "$APP" "$OUT/Cat-Cursor-Mac.zip"
