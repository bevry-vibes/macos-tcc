#!/bin/bash
set -eu

SERVICE=${1:?usage: tcc-reset.sh <service> <bundle-id>}
BUNDLE_ID=${2:?usage: tcc-reset.sh <service> <bundle-id>}

SERVICE=$(printf '%s' "$SERVICE" | tr '[:upper:]' '[:lower:]')

case "$SERVICE" in
	accessibility) SERVICE=Accessibility ;;
	screen|screencapture|screenrecording) SERVICE=ScreenCapture ;;
	input|inputmonitoring|listenevent) SERVICE=ListenEvent ;;
	fda|fulldiskaccess|systempolicyallfiles) SERVICE=SystemPolicyAllFiles ;;
esac

/usr/bin/tccutil reset "$SERVICE" "$BUNDLE_ID"
