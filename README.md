# macos-tcc

Shared macOS Transparency, Consent, and Control (TCC) checks, helper-app packaging, and reset scripts for automation apps.

The repository ships:

- a Rust crate, `macos-tcc`;
- a Swift package, `MacosTCC`;
- `tcc-doctor` command-line tools for Rust and Swift;
- a `tcc-helper` sample app;
- shell scripts for app bundles, icons, stable signing, install, and reset.

This is the code companion to [automate.md](https://github.com/bevry-vibes/skills/blob/main/automate.md).

## what it covers

| service | check | request |
| --- | --- | --- |
| Accessibility | `AXIsProcessTrusted` | `AXIsProcessTrustedWithOptions` |
| Screen Recording | `CGPreflightScreenCaptureAccess` | `CGRequestScreenCaptureAccess` |
| Input Monitoring | `CGPreflightListenEventAccess` | `CGRequestListenEventAccess` |
| Full Disk Access | protected-path probe | no request API |

Automation (Apple Events) is not covered. It is app-specific. Use the app's own Apple event call and `NSAppleEventsUsageDescription`.

The consuming app holds the grant. The library asks macOS about the current process. It does not receive a grant of its own.

## toolchains

- Rust `1.100.1`, pinned in `rust-toolchain.toml`.
- Swift `6.4.2` with Xcode `27.2`, pinned by the `xcode-27` CI image and `swift-tools-version: 6.4`.
- No Node dependency.

## use the crate

The Rust crate is published to crates.io. Swift and the scripts use this repository directly; no SwiftPM registry is needed.

### Rust

Use crates.io:

```toml
[dependencies]
macos-tcc = "0.1.2"
```

Or use a git tag, a path, or a vendored copy:

```toml
[dependencies]
macos-tcc = { git = "https://github.com/bevry-vibes/macos-tcc", tag = "v0.1.2" }
```

Or clone the repository and use a path:

```toml
[dependencies]
macos-tcc = { path = "../macos-tcc" }
```

### Swift

Use the repository URL with SwiftPM:

```swift
.package(url: "https://github.com/bevry-vibes/macos-tcc", from: "0.1.2")
```

The products are `MacosTCC`, `tcc-doctor`, and `tcc-helper`.


### Command line

```sh
cargo run --bin tcc-doctor
cargo run --bin tcc-doctor -- --json
cargo run --bin tcc-doctor -- --reset Accessibility com.example.myapp
```

```sh
swift run tcc-doctor
swift run tcc-doctor --json
swift run tcc-doctor --reset Accessibility com.example.myapp
```

By default, the doctor only reads the status. It does not request a permission. A request must run inside the app that should receive the grant.

### Helper app

Build the sample helper and wrap it in a signed app bundle:

```sh
swift build -c release --product tcc-helper
scripts/build-helper-app.sh .build/release/tcc-helper com.example.tcchelper "TCC Helper" icon.png 1.0
scripts/install-helper-app.sh "build/TCC Helper.app"
```

A downstream project can run the scripts in place and send its own binary:

```sh
../macos-tcc/scripts/build-helper-app.sh \
  ./target/release/my-helper \
  com.example.myhelper \
  "My Task Helper" \
  ./assets/icon.png \
  1.0 \
  ./build
```

The last argument is the output directory. It defaults to `build/` in this repository. Run `scripts/make-signing-identity.sh` once to create the shared `Bevry Self-Signing` identity. `build-helper-app.sh` calls `scripts/sign-helper-app.sh`, which uses `BEVRY_SIGN_IDENTITY` (or `MACOS_TCC_SIGN_IDENTITY`) when set, then `Bevry Self-Signing`, and falls back to ad-hoc signing with a warning.

The app opens and requests Accessibility by default. Pass a service name through `open` for another service:

```sh
open -a "$HOME/Applications/TCC Helper.app" --args screenCapture
```

Do not run the raw helper binary from a terminal for the first request. TCC can attribute the prompt to the terminal. Launch the signed app from `~/Applications`.

### Reset

```sh
scripts/tcc-reset.sh Accessibility com.example.tcchelper
scripts/tcc-reset.sh ScreenCapture com.example.tcchelper
scripts/tcc-reset.sh ListenEvent com.example.tcchelper
scripts/tcc-reset.sh SystemPolicyAllFiles com.example.tcchelper
```

`tcc-doctor --reset <service> <bundle-id>` does the same.

## API

Rust:

```rust
use macos_tcc::{Service, Status, status, request, reset};

let current: Status = status(Service::Accessibility);
let result: Status = request(Service::Accessibility);
reset(Service::Accessibility, "com.example.myapp")?;
```

Swift:

```swift
import MacosTCC

let current = MacosTCC.status(.accessibility)
let result = MacosTCC.request(.accessibility)
try MacosTCC.reset(.accessibility, bundleIdentifier: "com.example.myapp")
```

## rules

- Build a task-specific app. Do not grant a terminal or a general harness.
- Sign the app with a stable identity. An ad-hoc signature re-prompts on every rebuild.
- Launch the app with `open` or a double click. Do not launch the inner binary from a terminal for the first request.
- The prompt and the System Settings row must name the app.
- Grant only the service the task needs.
- Use the helper app for the request. The library does not request on behalf of the terminal.
- Run the scripts from a clone of this repository. Do not copy them into each project.

## development

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
swift build
swift test
bash -n scripts/*.sh
```

CI runs Rust formatting, Clippy, Rust tests, Swift build, and Swift tests on macOS.

Read [DESIGN.md](DESIGN.md) for the architecture and decisions. Read [automate.md](https://github.com/bevry-vibes/skills/blob/main/automate.md) for the permission rules.

## adopted by

- [aural-keyboard](https://github.com/bevry-vibes/aural-keyboard)
- [command-centre](https://github.com/bevry-vibes/command-centre)
- [macos-notification-settings-automator](https://github.com/bevry-vibes/macos-notification-settings-automator)

All three pin the `0.1.2` release. The `aural` crate publishes with `macos-tcc` from crates.io.

## license

<!-- LICENSE/ -->

## License

Unless stated otherwise all works are:

- Copyright &copy; [Benjamin Lupton](https://balupton.com)

and licensed under:

- [Reciprocal Public License 1.5](http://spdx.org/licenses/RPL-1.5.html)

<!-- /LICENSE -->
