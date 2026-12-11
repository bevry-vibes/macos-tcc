# scripts

| script | purpose |
| --- | --- |
| `build-helper-app.sh` | wrap a native binary in a signed `.app` with `LSUIElement`, a name, an optional icon, and an optional output directory |
| `install-helper-app.sh` | copy the app to `~/Applications`, register it, and open it |
| `make-icon.sh` | convert a 1024 pixel PNG to an `.icns` |
| `tcc-reset.sh` | reset a TCC service for a bundle identifier (works with macOS Bash 3.2) |

## boundary

The scripts build and install the app. The app requests the permission. Do not run the raw helper binary from a terminal for the first request. TCC can attribute the prompt to the terminal.

## signing identity

`build-helper-app.sh` uses `MACOS_TCC_SIGN_IDENTITY` when it is set. Otherwise it uses the first installed identity whose name contains `Code Signing`. Ad-hoc signing is the last resort and loses the grant on every rebuild.

Create a self-signed identity once with Keychain Access > Certificate Assistant > Create a Certificate. Set the certificate type to Code Signing and give it a name such as `My Task Helper Code Signing`.
