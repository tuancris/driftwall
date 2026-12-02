#!/usr/bin/env bash
# Builds Driftwall.app and a .dmg installer into dist/.
#
#   ./scripts/build-macos.sh              # universal binary (Apple Silicon + Intel)
#   ./scripts/build-macos.sh --native     # only this Mac's architecture (faster)
#
# Optional code signing / notarization (needs an Apple Developer account):
#   MACOS_SIGN_IDENTITY="Developer ID Application: Your Name (TEAMID)"
#   MACOS_NOTARY_PROFILE="profile-name"   # created with `xcrun notarytool store-credentials`
set -euo pipefail
cd "$(dirname "$0")/.."

APP_NAME=Driftwall
BIN=driftwall
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
DIST=dist
APP="$DIST/$APP_NAME.app"

if [[ "${1:-}" == "--native" ]]; then
  cargo build --release -p driftwall
  BINARY="target/release/$BIN"
  SUFFIX=$(uname -m)
else
  for target in aarch64-apple-darwin x86_64-apple-darwin; do
    rustup target add "$target" >/dev/null
    cargo build --release -p driftwall --target "$target"
  done
  mkdir -p target/universal
  lipo -create -output "target/universal/$BIN" \
    "target/aarch64-apple-darwin/release/$BIN" \
    "target/x86_64-apple-darwin/release/$BIN"
  BINARY="target/universal/$BIN"
  SUFFIX=universal
fi

echo "==> Creating $APP"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BINARY" "$APP/Contents/MacOS/$BIN"
cp assets/icon/driftwall.icns "$APP/Contents/Resources/"
sed "s/__VERSION__/$VERSION/g" packaging/macos/Info.plist > "$APP/Contents/Info.plist"

if [[ -n "${MACOS_SIGN_IDENTITY:-}" ]]; then
  codesign --force --options runtime --timestamp --sign "$MACOS_SIGN_IDENTITY" "$APP"
else
  # Ad-hoc signature: required on Apple Silicon, but not trusted by Gatekeeper.
  codesign --force --sign - "$APP"
fi

DMG="$DIST/$APP_NAME-$VERSION-macos-$SUFFIX.dmg"
VOLNAME="$APP_NAME $VERSION"
echo "==> Creating $DMG"
STAGE=$(mktemp -d)
RW_DMG="$STAGE.rw.dmg"
cleanup() {
  [[ -d "/Volumes/$VOLNAME" ]] && hdiutil detach -quiet -force "/Volumes/$VOLNAME" || true
  rm -rf "$STAGE" "$RW_DMG"
}
trap cleanup EXIT

# Contents: the app, a link to /Applications, a background with an arrow and
# the Driftwall icon for the mounted volume.
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
mkdir "$STAGE/.background"
swift packaging/macos/dmg/make-background.swift "$STAGE/bg.png" 1
swift packaging/macos/dmg/make-background.swift "$STAGE/bg@2x.png" 2
tiffutil -cathidpicheck "$STAGE/bg.png" "$STAGE/bg@2x.png" \
  -out "$STAGE/.background/background.tiff" 2>/dev/null
rm "$STAGE"/bg*.png

# Build a writable image first so Finder can store the window layout in it.
[[ -d "/Volumes/$VOLNAME" ]] && hdiutil detach -quiet -force "/Volumes/$VOLNAME"
# Leave headroom: hdiutil sizes the image to fit only the staged files.
SIZE_MB=$(( $(du -sm "$STAGE" | cut -f1) + 20 ))
hdiutil create -quiet -volname "$VOLNAME" -srcfolder "$STAGE" -fs HFS+ \
  -format UDRW -size "${SIZE_MB}m" -ov "$RW_DMG"
hdiutil attach -quiet -readwrite -noverify -noautoopen "$RW_DMG"
MOUNT="/Volumes/$VOLNAME"
SetFile -a V "$MOUNT/.background"

# Window layout: app on the left, arrow, Applications on the right.
# Needs Finder automation permission; the dmg still works without it.
if ! osascript <<APPLESCRIPT
tell application "Finder"
  tell disk "$VOLNAME"
    open
    set current view of container window to icon view
    set toolbar visible of container window to false
    set statusbar visible of container window to false
    set the bounds of container window to {200, 120, 860, 548}
    set opts to the icon view options of container window
    set arrangement of opts to not arranged
    set icon size of opts to 128
    set text size of opts to 13
    set background picture of opts to file ".background:background.tiff"
    set position of item "$APP_NAME.app" of container window to {165, 190}
    set position of item "Applications" of container window to {495, 190}
    update without registering applications
    delay 1
    close
  end tell
end tell
APPLESCRIPT
then
  echo "warning: could not style the dmg window (allow Terminal to control Finder)" >&2
fi

# Volume icon. Added after the Finder step because Finder deletes it.
cp assets/icon/driftwall.icns "$MOUNT/.VolumeIcon.icns"
SetFile -a V "$MOUNT/.VolumeIcon.icns"
SetFile -a C "$MOUNT"
sync
hdiutil detach -quiet "$MOUNT"

rm -f "$DMG"
hdiutil convert -quiet "$RW_DMG" -format UDZO -imagekey zlib-level=9 -o "$DMG"

# Show the Driftwall icon on the .dmg file itself (local copies only; the
# icon is not kept when the file is downloaded from a browser).
swift - "$DMG" assets/icon/driftwall.icns <<'SWIFT' || true
import AppKit
let a = CommandLine.arguments
_ = NSWorkspace.shared.setIcon(NSImage(contentsOfFile: a[2]), forFile: a[1], options: [])
SWIFT

if [[ -n "${MACOS_SIGN_IDENTITY:-}" ]]; then
  codesign --force --timestamp --sign "$MACOS_SIGN_IDENTITY" "$DMG"
  if [[ -n "${MACOS_NOTARY_PROFILE:-}" ]]; then
    xcrun notarytool submit "$DMG" --keychain-profile "$MACOS_NOTARY_PROFILE" --wait
    xcrun stapler staple "$DMG"
  fi
fi

echo "==> Done"
ls -lh "$DMG"
