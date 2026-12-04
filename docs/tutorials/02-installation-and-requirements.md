# 02. Installation and environment requirements

## Purpose and expected outcome

Understand exactly what you need installed before using OmniForge, and
why the requirement list depends on which build targets you plan to
use. By the end, you'll know which of your project's targets you can
build today, on your current machine.

## Prerequisites

None yet — this tutorial is about preparing your machine, not using a
project.

## Always required

- **A stable Rust toolchain** (see
  [`rust-toolchain.toml`](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/rust-toolchain.toml)) and Cargo. This is
  required for every target, because `rai` itself is a Rust binary and
  several adapters (`rust-backend`, `windows-desktop`, `android-gradle`)
  shell out to `rustc` directly.

Install Rust from [rustup.rs](https://rustup.rs) if you don't have it:

```sh
rustc --version
cargo --version
```

## Required per target

Only install what your project actually uses — `rai doctor` (see
[03. Installing and verifying the RAI CLI](03-installing-and-verifying-the-cli.md))
tells you exactly what's missing for your specific project.

| Target / adapter | What you need |
|---|---|
| `web` (`web-static`) | Nothing beyond Rust — this adapter renders in-process. |
| `backend` (`python-backend`) | A Python 3 interpreter reachable as `python3`, `python`, or (on Windows) the `py` launcher. |
| `backend` (`node-backend` / `typescript-backend`) | A Node.js interpreter reachable as `node` (or `nodejs` on Debian/Ubuntu). |
| `backend` (`go-backend`) | A Go toolchain on `PATH`. |
| `backend` (`rust-backend`) | Nothing extra — this is the same Rust toolchain you already installed. |
| `backend` (`java-backend`) | A JDK (`javac` + `java`) on `PATH`. |
| `android` (`android-gradle`) | A real Android SDK (at least one platform + build-tools), a JDK, and a Gradle distribution discoverable on your machine — typically all three already exist if Android Studio is installed. |
| `windows` (`windows-desktop`) | Nothing extra beyond the Rust toolchain above. |
| game projects (`rai game *`) | The real engine binary for whichever engine your `game.yaml` names — Godot, Unity, Unreal, or (for Bevy) nothing extra, since Bevy is a normal Rust/Cargo dependency. |

## Optional, for contributing to OmniForge itself

- **Node.js 18+** for the additive, real-browser Playwright test suite
  (`integration-tests/browser/`) — not needed to install or use the CLI
  as an end user.

See the root [README.md's "Requirements and prerequisites"](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#requirements-and-prerequisites)
section for the single source of truth this tutorial summarizes — if
the two ever disagree, trust the README.

## Common errors

- **"no such command" / `rai` not found after install**: your Cargo
  install root (`~/.cargo/bin` by default) isn't on `PATH`. This is a
  general `cargo install` requirement, not specific to OmniForge.
- **`E-ADAPTER-TOOLCHAIN-MISSING`** when building a `backend` target:
  none of that adapter's known interpreter names resolved on `PATH`.
  Run `rai doctor` to see exactly which name it tried.
- **`E-ANDROID-TOOLCHAIN-MISSING`** when building `android`: the
  message names exactly which of SDK/JDK/Gradle is missing — see
  [ADR 0011](../decisions/0011-android-gradle-adapter.md) for how each
  is discovered.

## Where to go next

- [03. Installing and verifying the RAI CLI](03-installing-and-verifying-the-cli.md)
- [01. Introduction](01-introduction.md) if you arrived here first.

## Support status

The `web`/Rust-toolchain requirement is Verified on every platform this
project tests in CI. Several backend/Android requirements are
**Verified on Windows only** — macOS/Linux discovery logic exists and
is implemented the same way, but has not been exercised on an actual
macOS/Linux machine by this project. See the root
[README's implementation status table](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#current-implementation-status)
for the authoritative per-adapter breakdown.
