#!/bin/bash
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
BINARY=${1:?usage: build-helper-app.sh <binary> <bundle-id> <display-name> [icon.png] [version] [out-dir]}
BUNDLE_ID=${2:?usage: build-helper-app.sh <binary> <bundle-id> <display-name> [icon.png] [version] [out-dir]}
DISPLAY_NAME=${3:?usage: build-helper-app.sh <binary> <bundle-id> <display-name> [icon.png] [version] [out-dir]}
ICON=${4:-}
VERSION=${5:-1.0}
OUT_DIR=${6:-${MACOS_TCC_BUILD_DIR:-$ROOT/build}}
[ -x "$BINARY" ] || { echo "binary is not executable: $BINARY" >&2; exit 1; }

EXECUTABLE=$(basename "$BINARY")
APP="$OUT_DIR/$DISPLAY_NAME.app"
mkdir -p "$OUT_DIR"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BINARY" "$APP/Contents/MacOS/$EXECUTABLE"
chmod +x "$APP/Contents/MacOS/$EXECUTABLE"
cp "$ROOT/templates/Info.plist" "$APP/Contents/Info.plist"
plutil -replace CFBundleIdentifier -string "$BUNDLE_ID" "$APP/Contents/Info.plist"
plutil -replace CFBundleName -string "$DISPLAY_NAME" "$APP/Contents/Info.plist"
plutil -replace CFBundleDisplayName -string "$DISPLAY_NAME" "$APP/Contents/Info.plist"
plutil -replace CFBundleExecutable -string "$EXECUTABLE" "$APP/Contents/Info.plist"
plutil -replace CFBundleShortVersionString -string "$VERSION" "$APP/Contents/Info.plist"
plutil -replace CFBundleVersion -string "$VERSION" "$APP/Contents/Info.plist"

if [ -n "$ICON" ]; then
	"$ROOT/scripts/make-icon.sh" "$ICON" "$APP/Contents/Resources/AppIcon.icns"
else
	plutil -remove CFBundleIconFile "$APP/Contents/Info.plist"
fi

IDENTITY=${MACOS_TCC_SIGN_IDENTITY:-}
if [ -z "$IDENTITY" ]; then
	# Prefer a self-signed identity named "... Code Signing". The Apple
	# Development identity also works, but a self-signed one does not expire
	# with a team membership.
	IDENTITY=$(security find-identity -v -p codesigning 2>/dev/null \
		| sed -n 's/.*"\(.*\)"/\1/p' \
		| grep -i 'code signing' \
		| head -1 || true)
fi
if [ -z "$IDENTITY" ]; then
	IDENTITY="-"
	echo "warning: no stable signing identity found; using ad-hoc signing" >&2
	echo "warning: the TCC grant will be invalidated on every rebuild" >&2
	echo "warning: set MACOS_TCC_SIGN_IDENTITY to a self-signed Code Signing identity" >&2
fi

codesign --force --sign "$IDENTITY" "$APP"
echo "built: $APP"
echo "identity: $IDENTITY"
codesign -d -r- "$APP" 2>&1 | tail -1
