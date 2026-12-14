#!/bin/bash
set -eu

# Sign an app bundle with the shared Bevry self-signed identity. The identity
# is local and unnotarised; TCC grants remain keyed to the bundle identifier.
APP=${1:?usage: sign-helper-app.sh <app-path>}
IDENTITY=${BEVRY_SIGN_IDENTITY:-${MACOS_TCC_SIGN_IDENTITY:-}}

if [ -z "$IDENTITY" ]; then
	if security find-certificate -c 'Bevry Self-Signing' -p >/dev/null 2>&1; then
		IDENTITY='Bevry Self-Signing'
	else
		IDENTITY='-'
		echo "warning: no Bevry Self-Signing identity found; using ad-hoc signing" >&2
		echo "warning: run scripts/make-signing-identity.sh; TCC grant will not survive rebuilds" >&2
	fi
fi

codesign --force --sign "$IDENTITY" "$APP"
printf 'identity: %s\n' "$IDENTITY"
codesign -d -r- "$APP" 2>&1 | tail -1
