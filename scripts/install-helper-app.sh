#!/bin/bash
set -eu

APP=${1:?usage: install-helper-app.sh <path/to/App.app>}
[ -d "$APP" ] || { echo "missing app: $APP" >&2; exit 1; }
NAME=$(basename "$APP")
DEST="$HOME/Applications/$NAME"
LSREGISTER=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister

mkdir -p "$HOME/Applications"
rm -rf "$DEST"
cp -R "$APP" "$DEST"
"$LSREGISTER" -f "$DEST"
open "$DEST"
echo "installed: $DEST"
