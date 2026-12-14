* Assisted-by: OpenCode · DeepSeek V4.1 Flash <opencode-opencodego-deepseekv41flash@local>
* Companion: [1796976040476-scaffold-macos-tcc.companion.md](1796976040476-scaffold-macos-tcc.companion.md)

# Scaffold macos-tcc

## status

Complete. Published at <https://github.com/bevry-vibes/macos-tcc>; latest tag `v0.1.1`.

## goal

Create a shared repository for macOS TCC checks, helper-app packaging, and reset scripts. Provide Rust and Swift libraries, a doctor CLI, a helper sample, and shell scripts. Reference it from the upstream `automate.md`.

## context

The TCC logic was duplicated across `aural-keyboard`, `command-centre`, and `macos-notification-settings-automator`. The upstream guide documented the same rules. The repository is the distribution. No crates.io or SwiftPM registry is required.

## decisions

- One repository with a root `Cargo.toml` and a root `Package.swift`.
- Scope the libraries to Accessibility, Screen Recording, Input Monitoring, and Full Disk Access.
- Exclude Automation because it is app-specific.
- Keep the helper app sample and the shell scripts in the repository.
- Distribute by git tag, path, or vendor copy.

## steps

1. [x] Scaffold the Bevry base files, license, `AGENTS.md`, `DESIGN.md`, and this plan.
2. [x] Add the Rust crate, the Swift package, the doctor binaries, and the helper sample.
3. [x] Add the app-bundle, icon, signing, install, and reset scripts.
4. [x] Add tests and CI for Rust, Swift, shell, and the packaged helper app.
5. [x] Reference the repository from `automate.md`.
6. [x] Create the public GitHub repository and tag the first release.

## verification

- `cargo fmt --check` passes.
- `cargo clippy --all-targets -- -D warnings` passes.
- `cargo test` passes.
- `swift build` and `swift test` pass.
- `bash -n scripts/*.sh` passes.
- `scripts/build-helper-app.sh` builds a signed app with a stable identity.
- The helper app's `Info.plist` has the expected name, bundle identifier, icon, and `LSUIElement`.

## open items

- Adopt the crate in `aural-keyboard` and `command-centre`.
- Adopt the Swift package in `macos-notification-settings-automator`.
- Add Automation support if a safe general API exists.
- Add a release workflow and a menu-bar helper template.
- Add a `doctor` view to the helper-app template.
