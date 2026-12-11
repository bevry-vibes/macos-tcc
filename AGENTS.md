# AGENTS.md

This project conforms to Bevry's skills.
Reference their remote URLs only — do not pull their contents into this file.
When a referenced skill applies with your project's tweaks, the local `<name>.md` file at this repo root references the remote URL and lists the tweaks underneath;
this process is documented in the upstream repo's [local tweaks pattern](https://github.com/bevry-vibes/skills#local-tweaks-pattern).

- https://github.com/bevry-vibes/skills/blob/main/policy.md — **applies**. Check reciprocity with `agent-detect` before agent work.
- https://github.com/bevry-vibes/skills/blob/main/license.md — **applies**. Use RPL-1.5 for agent-generated work.
- https://github.com/bevry-vibes/skills/blob/main/conventions.md — **applies**. Follow Simplified Technical English and keep plans in `.plans/`.
- https://github.com/bevry-vibes/skills/blob/main/secrets.md — **applies**. Keep secrets out of this repository.
- https://github.com/bevry-vibes/skills/blob/main/author.md — **applies**. Use the system git identity and fresh `agent-detect` trailers.
- https://github.com/bevry-vibes/skills/blob/main/commits.md — **applies**. Use Conventional Commits and one logical change per commit.
- https://github.com/bevry-vibes/skills/blob/main/plans.md — **applies**. Keep plans and companions in `.plans/`.
- https://github.com/bevry-vibes/skills/blob/main/design.md — **applies**. Keep evergreen decisions in `DESIGN.md`.
- https://github.com/bevry-vibes/skills/blob/main/build.md — **applies**. The helper app is a macOS app with TCC and a stable signature.
- https://github.com/bevry-vibes/skills/blob/main/automate.md — **applies**. This repository is the code companion for scoped macOS permissions.
- https://github.com/bevry-vibes/skills/blob/main/python.md — **does not apply**. The code is Rust, Swift, and shell.
- https://github.com/bevry-vibes/skills/blob/main/powershell.md — **does not apply**. The project has no PowerShell code.
- https://github.com/bevry-vibes/skills/blob/main/zig.md — **does not apply**. The project has no Zig code.
- https://github.com/bevry-vibes/skills/blob/main/zcode.md — **does not apply**. This session has no ZCode delegation.
- https://github.com/bevry-vibes/skills/blob/main/minimax.md — **does not apply**. This project uses no MiniMax model tweaks.
- https://github.com/bevry-vibes/skills/blob/main/emdash.md — **does not apply**. This project has no EmDash deployment.
- https://github.com/bevry-vibes/skills/blob/main/cloudflare.md — **does not apply**. This project has no Cloudflare deployment.

## project rules

- The Rust crate is published to crates.io for Cargo consumers and published dependents. Swift and the scripts use the repository directly. Do not publish a SwiftPM registry.
- Keep the Rust and Swift APIs aligned. Add a test when a service name or status changes.
- Pin Rust and Swift to the latest stable versions in `rust-toolchain.toml`, `Package.swift`, and CI. Pin Node if a Node dependency is added.
- Scope the crate to TCC checks and resets. Do not add UI automation.
- Never request a permission from a terminal or a general harness. Build and sign an app, then launch it with `open`.
- Keep the helper app signed with a stable identity. Ad-hoc signing breaks the grant on every rebuild.
- The helper app holds the grant. The library only checks the current process.
- Use the shell scripts for app bundles, icons, signing, install, and reset. Do not duplicate the steps in a project.
- Read `DESIGN.md` before changing the public API or the distribution model.
