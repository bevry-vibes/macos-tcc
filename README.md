# macos-tcc

Shared macOS Transparency, Consent, and Control (TCC) checks, helper-app packaging, and reset scripts for automation apps.

The repository ships:

- a Rust crate, `macos-tcc`;
- a Swift package, `MacosTCC`;
- `tcc-doctor` command-line tools for Rust and Swift;
- a `tcc-helper` sample app;
- shell scripts for app bundles, icons, stable signing, install, and reset.

This is the code companion to [automate.md](https://github.com/bevry-vibes/skills/blob/main/automate.md).

## naming on macOS 27.3

On macOS 27.3 and later, the user-facing permission is **System & App Protection Override**. Earlier macOS calls it Accessibility, and the Accessibility pane on macOS 27.3 lists only Apple-designated Accessibility apps. The TCC service key, reset name, and API identifiers keep the historical name: `Service::Accessibility`, `.accessibility`, `tccutil reset Accessibility`, and `AXIsProcessTrusted`.

## what it covers

| service | check | request |
| --- | --- | --- |
| System & App Protection Override | `AXIsProcessTrusted` | `AXIsProcessTrustedWithOptions` |
| Screen Recording | `CGPreflightScreenCaptureAccess` | `CGRequestScreenCaptureAccess` |
| Input Monitoring | `CGPreflightListenEventAccess` | `CGRequestListenEventAccess` |
| Full Disk Access | protected-path probe | no request API |

Automation (Apple Events) is not covered. It is app-specific. Use the app's own Apple event call and `NSAppleEventsUsageDescription`.

The TCC service key and reset name for System & App Protection Override is `Accessibility`.

The consuming app holds the grant. The library asks macOS about the current process. It does not receive a grant of its own.

## macOS 27 notes

- **Other apps' data (macOS 27):** access to another developer's app data containers and app group containers is denied by default and no longer prompts. The user grants a specific container in System Settings > Privacy & Security > Files & Folders. An app with a bundle identifier can receive the grant. A process without one needs Full Disk Access. Reset names: `SystemPolicyAppData`, `SystemPolicyAppDataDetailed`.
- **Folder-scoped Full Disk Access (macOS 27.3):** the user can grant Full Disk Access to chosen folders only. Choose Folder appears when the user approves the request, and the info button in Files & Folders edits folder grants.
- **System & App Protection Override and per-target access (macOS 27.3):** on macOS 27.3 the user approves non-Apple apps under System & App Protection Override; the Accessibility pane lists only Apple-designated apps. `AXIsProcessTrustedWithOptions` accepts `kAXTrustedCheckOptionTargetBundleIdentifier` (one bundle identifier or an array) with `kAXTrustedCheckOptionPrompt` to check or request access to those apps only. `kAXTrustedCheckTargetAllApplications` means every app. The result is advisory and a rejected request returns `kAXErrorAPIDisabled`.
- **Who gets a prompt:** macOS 27.3 shows the prompt only for Apple-entitled apps. Settings panes can be separate ExtensionKit processes: the Notifications pane is `com.apple.Notifications-Settings.extension`, so include it in the target request when a helper drives Notifications. Such extensions are `XPC!` bundles that Choose Apps cannot select; a System Settings-only per-target grant exposes only the sidebar. If per-target access cannot cover the extension or synthetic input is needed, the user must grant Override System Protections to the task-specific helper only. For regular apps, click + in System Settings > Privacy & Security > System & App Protection Override, choose Recently Requested (or Choose App…), choose Choose Apps, select the target apps, and pick At Any Time or Ask First. Ask First shows a temporary Allow Until Tomorrow prompt that can lapse when the target restarts or the screen locks.
- **Synthetic input:** per-target access does not grant `CGEventPost`. `CGPreflightPostEventAccess()` stays false and WindowServer rejects posts with EventQuarantine. Posting input events needs the broad Override System Protections grant under System & App Protection Override.
- Reset name: `Accessibility` covers both global and per-target System & App Protection Override grants.

## toolchains

- Rust `1.100.1`, pinned in `rust-toolchain.toml`.
- Swift `6.4.4` with Xcode `27.3`, pinned by the `xcode-27` CI image and `swift-tools-version: 6.4`.
- No Node dependency.

## use the crate

The Rust crate is published to crates.io. Swift and the scripts use this repository directly; no SwiftPM registry is needed.

### Rust

Use crates.io:

```toml
[dependencies]
macos-tcc = "0.2.0"
```

Or use a git tag, a path, or a vendored copy:

```toml
[dependencies]
macos-tcc = { git = "https://github.com/bevry-vibes/macos-tcc", tag = "v0.2.0" }
```

Or clone the repository and use a path:

```toml
[dependencies]
macos-tcc = { path = "../macos-tcc" }
```

### Swift

Use the repository URL with SwiftPM:

```swift
.package(url: "https://github.com/bevry-vibes/macos-tcc", from: "0.2.0")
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

The sample app opens and requests System & App Protection Override access by default. Its internal TCC service key is `Accessibility`. Pass a service name through `open` for another service:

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

In reset commands, `Accessibility` is the TCC service name that resets System & App Protection Override on macOS 27.3.

## API

The API identifiers keep the historical TCC service name `Accessibility`; on macOS 27.3 and later users approve it under System & App Protection Override.

Rust:

```rust
use macos_tcc::{
	Service, Status, accessibility_for, request, request_accessibility_for, reset, status,
};

let current: Status = status(Service::Accessibility);
let result: Status = request(Service::Accessibility);
let settings = accessibility_for(&["com.apple.systempreferences"]);
let requested = request_accessibility_for(&["com.apple.systempreferences"]);
reset(Service::Accessibility, "com.example.myapp")?;
```

Swift:

```swift
import MacosTCC

let current = MacosTCC.status(.accessibility)
let result = MacosTCC.request(.accessibility)
let settings = MacosTCC.accessibility(targets: ["com.apple.systempreferences"])
let requested = MacosTCC.requestAccessibility(targets: ["com.apple.systempreferences"])
try MacosTCC.reset(.accessibility, bundleIdentifier: "com.example.myapp")
```

## rules

- Build a task-specific app. Do not grant a terminal or a general harness.
- Sign the app with a stable identity. An ad-hoc signature re-prompts on every rebuild.
- Launch the app with `open` or a double click. Do not launch the inner binary from a terminal for the first request.
- The prompt and the System Settings row must name the app.
- Grant only the service the task needs. On macOS 27.3 or later, request access only for the target apps the helper controls (approved under System & App Protection Override).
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

All three pin the `0.2.0` release. The `aural` crate publishes with `macos-tcc` from crates.io.

## license

<!-- LICENSE/ -->

## License

Unless stated otherwise all works are:

- Copyright &copy; [Benjamin Lupton](https://balupton.com)

and licensed under:

- [Reciprocal Public License 1.5](http://spdx.org/licenses/RPL-1.5.html)

<!-- /LICENSE -->
