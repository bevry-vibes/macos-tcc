* Assisted-by: OpenCode · DeepSeek V4.1 Flash <opencode-opencodego-deepseekv41flash@local>

# Design

## 1. Problem and goals

macOS TCC checks were duplicated in several projects:

- `aural-keyboard` has Input Monitoring preflight and self-disclaim.
- `command-centre` has a Full Disk Access probe.
- `macos-notification-settings-automator` has a helper app approved under System & App Protection Override with a stable signature, icon, and file protocol.
- `automate.md` documents the same rules for every project.

The goals are:

- one place for TCC checks in Rust and Swift;
- one place for the helper-app packaging and signing recipe;
- no SwiftPM registry dependency; the Rust crate is also published to crates.io for published dependents;
- a small API that a task-specific app can adopt through crates.io, a git tag, a path, or a vendor copy;
- no terminal or general-harness grant.

The non-goals are:

- UI automation;
- Apple Events automation;
- a network service;
- a general app framework.

## 2. Architecture

The repository root has two manifests:

- `Cargo.toml` for the Rust crate;
- `Package.swift` for the Swift package.

The file trees do not collide:

- Rust uses `src/`, `tests/`, and `Cargo.toml`;
- Swift uses `Sources/`, `Tests/`, and `Package.swift`;
- both use `README.md`, `LICENSE.md`, and `scripts/`.

The Rust crate is `macos-tcc`. The Swift package is `MacosTCC`.

The products are:

- Rust: the `macos-tcc` library and the `tcc-doctor` binary.
- Swift: the `MacosTCC` library, the `tcc-doctor` binary, and the `tcc-helper` sample app.

The shell scripts build a helper app from a native binary:

- `build-helper-app.sh` creates the bundle, sets the `Info.plist`, adds the icon, and signs it;
- `install-helper-app.sh` installs to `~/Applications`, registers the app, and opens it;
- `make-icon.sh` converts a 1024 pixel PNG to an icon set;
- `tcc-reset.sh` wraps `tccutil reset`.

## 3. Protocol and data decisions

The TCC services are:

| service | Rust value | Swift value | `tccutil` name | check |
| --- | --- | --- | --- | --- |
| System & App Protection Override | `Service::Accessibility` | `.accessibility` | `Accessibility` | `AXIsProcessTrusted` |
| Screen Recording | `Service::ScreenCapture` | `.screenCapture` | `ScreenCapture` | `CGPreflightScreenCaptureAccess` |
| Input Monitoring | `Service::InputMonitoring` | `.inputMonitoring` | `ListenEvent` | `CGPreflightListenEventAccess` |
| Full Disk Access | `Service::FullDiskAccess` | `.fullDiskAccess` | `SystemPolicyAllFiles` | protected-path probe |

The status values are `Granted`, `NotGranted`, `Unknown`, and `Unavailable`.

On macOS 27.3 and later, the user-facing permission is System & App Protection Override. Earlier macOS calls it Accessibility, and the Accessibility pane on macOS 27.3 lists only Apple-designated Accessibility apps. The service key, reset name, enum values, and API identifiers keep the historical name `Accessibility`: `Service::Accessibility`, `.accessibility`, `tccutil reset Accessibility`, and `AXIsProcessTrusted`.

Full Disk Access has no preflight or request API. The probe opens a protected path and reads no content. The paths are `/Library/Preferences/com.apple.TimeMachine.plist`, then the user Time Machine plist, then Safari history. macOS 27 protects the user TCC database even from a Full Disk Access app, so the Time Machine plist is the primary probe.

Automation (Apple Events) is not in the crate. It is app-specific. The app must send its own event and declare `NSAppleEventsUsageDescription`.

The repository is the distribution for Swift and the scripts:

- Rust consumers use crates.io, a git tag, a path, or a vendored copy;
- Swift consumers use the repository URL with SwiftPM;
- no SwiftPM registry publication is required.

## 4. Hard-won lessons

### macOS 27 permissions

- Access to another developer's app data containers and app group containers is denied by default and does not prompt. The user manages it per container in Files & Folders. A container grant needs a bundle identifier; processes without one need Full Disk Access.
- On 27.3, Full Disk Access can cover chosen folders. A folder grant and a container grant both key to the code requirement.
- On 27.3, System & App Protection Override is per target app. The user approves non-Apple apps under System Settings > Privacy & Security > System & App Protection Override; the Accessibility pane lists only Apple-designated apps. `AXIsProcessTrustedWithOptions` takes `kAXTrustedCheckOptionTargetBundleIdentifier` (a bundle identifier or an array) and `kAXTrustedCheckOptionPrompt`; the result is advisory and `kAXErrorAPIDisabled` reports a rejected request. `AXIsProcessTrusted()` alone is true when the process can access all apps or at least one app.
- The system prompt appears only for Apple-entitled apps. Other apps list under Recently Requested, and the user picks Choose Apps or Override System Protections. Ask First grants are temporary and can lapse on target restart or screen lock.
- Per-target access does not grant synthetic input. `CGPreflightPostEventAccess()` is false and WindowServer rejects `CGEvent.post` with EventQuarantine. `CGEvent.postToPid` mouse clicks do not register.
- Service names for `tccutil reset` on 27.3: `Accessibility` (the reset name for System & App Protection Override), `ScreenCapture`, `ListenEvent`, `AppleEvents`, `SystemPolicyAllFiles`, `SystemPolicyAppData`, `SystemPolicyAppDataDetailed`.

### the app holds the grant

A TCC grant is keyed to the app's code requirement. The library only checks the current process. A helper app must request the grant itself.

### the terminal is the wrong subject

A grant to Terminal or Ghostty covers every command the terminal starts. The prompt is misleading. Build a task-specific app, sign it, and grant only that app.

### an app bundle is the simplest TCC subject

LaunchServices gives the app its own responsible process. The prompt names the app. A raw binary launched from a shell can be attributed to the shell.

### a stable signature is load-bearing

An ad-hoc signature has only a cdhash. Every rebuild changes it, so the grant is lost. Use `scripts/make-signing-identity.sh` to create the shared `Bevry Self-Signing` certificate once, and sign every helper with `scripts/sign-helper-app.sh`. The identity is local and unnotarised; it stabilises the code requirement, while the bundle identifier keeps each app's grants separate.

### Full Disk Access has no preflight

Use a protected path. A missing file means "try the next path", not "denied". Do not request Full Disk Access when a scoped API is enough.

## 5. Decision register

| decision | reason | reopen when |
| --- | --- | --- |
| One repository for Rust and Swift | the TCC logic is the same and the lessons are shared | a language needs a different release cadence |
| Publish the Rust crate to crates.io | the aural release flow and cargo-install consumers need a registry version | a consumer needs a different registry |
| No SwiftPM registry | SwiftPM resolves the repository URL directly | a consumer needs registry resolution |
| Exclude Automation | Apple Events need an app-specific target | a safe general probe exists |
| Keep the helper app sample | it proves the bundle/signing flow | a consumer ships its own app template |
| Keep the scripts in this repository | packaging and signing are part of the TCC workflow | a separate packaging tool becomes mature |
| Pin Rust and Swift to the latest stable versions | a shared library must build with current toolchains | a supported platform lags behind |

## 6. Open items

- Add the other-app data reset names to the reset scripts when the wrappers accept them.

- Add Automation support if a safe general API exists.
- Add a macOS CI matrix for the Swift package with a full Xcode SDK.
- Add GitHub release automation for the Swift package and helper scripts.
- Add a helper-app template with a menu-bar icon and a `doctor` view.
