#!/bin/bash
# Builds "Play Solvane.app" and zips it as Play-Solvane-macOS.zip in the
# folder given (default: the current one). Run on macOS (sips, iconutil,
# codesign and ditto ship with it). The app is signed ad hoc, not by an
# Apple developer ID: macOS asks once (System Settings > Privacy & Security >
# Open Anyway) before it opens.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:-.}"
version="$(tr -d '[:space:]' < "$here/../../../VERSION")"
work="$(mktemp -d)"
app="$work/Play Solvane.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$here/play-solvane.sh" "$app/Contents/MacOS/play-solvane"
chmod +x "$app/Contents/MacOS/play-solvane"
sed "s/@VERSION@/$version/" "$here/Info.plist" > "$app/Contents/Info.plist"

# The icon from the Windows launcher's .ico.
icons="$work/Solvane.iconset"
mkdir "$icons"
sips -s format png "$here/../Solvane.ico" --out "$work/icon.png" >/dev/null
for size in 16 32 128 256 512; do
    sips -z $size $size "$work/icon.png" --out "$icons/icon_${size}x${size}.png" >/dev/null
    sips -z $((size * 2)) $((size * 2)) "$work/icon.png" --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$app/Contents/Resources/Solvane.icns"

codesign --force --sign - "$app"
mkdir -p "$out"
ditto -c -k --keepParent "$app" "$out/Play-Solvane-macOS.zip"
rm -rf "$work"
echo "$out/Play-Solvane-macOS.zip"
