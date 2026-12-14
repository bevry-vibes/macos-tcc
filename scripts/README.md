# scripts

| script | purpose |
| --- | --- |
| `build-helper-app.sh` | wrap a native binary in a signed `.app` with `LSUIElement`, a name, an optional icon, and an optional output directory |
| `install-helper-app.sh` | copy the app to `~/Applications`, register it, and open it |
| `make-icon.sh` | convert a 1024 pixel PNG to an `.icns` |
| `tcc-reset.sh` | reset a TCC service for a bundle identifier (works with macOS Bash 3.2) |
| `make-signing-identity.sh` | create the shared `Bevry Self-Signing` identity once in the login keychain |
| `sign-helper-app.sh` | sign an app bundle with the shared identity, or with `BEVRY_SIGN_IDENTITY` |

## boundary

The scripts build and install the app. The app requests the permission. Do not run the raw helper binary from a terminal for the first request. TCC can attribute the prompt to the terminal.

## signing identity

Run `scripts/make-signing-identity.sh` once on each Mac. It creates `Bevry Self-Signing`, a self-signed code-signing certificate in the login keychain. It is local and unnotarised: it gives TCC a stable identity, not a trusted Bevry authority.

`build-helper-app.sh` calls `scripts/sign-helper-app.sh`, which uses `BEVRY_SIGN_IDENTITY` (or the legacy `MACOS_TCC_SIGN_IDENTITY`) when set, then `Bevry Self-Signing`. Ad-hoc signing is the last resort and loses the grant on every rebuild. Downstream projects can call `sign-helper-app.sh` directly.
