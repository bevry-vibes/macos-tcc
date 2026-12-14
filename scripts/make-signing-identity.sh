#!/bin/bash
set -eu

# Create the shared local code-signing identity once. It is a self-signed
# certificate in the login keychain, not a trusted Bevry authority. Any app
# signed with it is an unnotarised local build; TCC grants stay scoped by
# bundle identifier.
NAME="Bevry Self-Signing"
ORG="bevry"
DAYS=3650
KEYCHAIN=${BEVRY_KEYCHAIN:-$HOME/Library/Keychains/login.keychain-db}
PASSWORD=bevry-local-signing

if security find-certificate -c "$NAME" -p "$KEYCHAIN" >/dev/null 2>&1; then
	printf '%s\n' "$NAME"
	exit 0
fi

TMP=$(mktemp -d "${TMPDIR:-/tmp}/bevry-self-signing.XXXXXX")
trap 'rm -rf "$TMP"' EXIT

openssl req -x509 -newkey rsa:3072 -nodes -sha256 -days "$DAYS" \
  -keyout "$TMP/key.pem" -out "$TMP/cert.pem" \
  -subj "/CN=$NAME/O=$ORG" \
  -addext 'basicConstraints=critical,CA:FALSE' \
  -addext 'keyUsage=critical,digitalSignature' \
  -addext 'extendedKeyUsage=codeSigning' 2>/dev/null

# macOS security import needs the legacy PKCS#12 encoding.
openssl pkcs12 -export -legacy -out "$TMP/identity.p12" \
  -inkey "$TMP/key.pem" -in "$TMP/cert.pem" \
  -name "$NAME" -passout "pass:$PASSWORD" 2>/dev/null

security import "$TMP/identity.p12" -k "$KEYCHAIN" \
  -P "$PASSWORD" -T /usr/bin/codesign >/dev/null
security add-trusted-cert -r trustRoot -p codeSign -k "$KEYCHAIN" "$TMP/cert.pem" >/dev/null

printf '%s\n' "$NAME"
