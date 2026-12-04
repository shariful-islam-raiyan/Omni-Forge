# Installation

The authoritative, kept-up-to-date installation instructions live in the
README's [Installation](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#installation) section — this page
exists for discoverability from within `docs/`, and summarizes the
decision points rather than duplicating every command.

## Which option to use

| You are... | Use |
|---|---|
| Installing OmniForge to use it on a new project | `cargo install --git https://github.com/shariful-islam-raiyan/Omni-Forge --branch main omni-cli` |
| Contributing to OmniForge itself, or want to read/modify the source | `git clone` + `cargo install --path crates/omni-cli` |
| Just trying it out once, without installing anything permanently | `git clone` + `cargo run -p omni-cli -- <command>` |

All three require a stable [Rust toolchain](https://rustup.rs) — there is
no installation path that avoids needing Rust, because `rai` is not yet
distributed as a prebuilt binary (see below).

## What gets installed

Every option above installs **two** binaries from the same `omni-cli`
crate: `rai` (the primary command) and `omni` (a deprecated
compatibility alias with identical behavior — see
[migration-omni-to-rai.md](migration-omni-to-rai.md)).

## Prebuilt binaries

**Not published yet — no tag has been pushed.** A release workflow
(`.github/workflows/release.yml`) now exists and builds, packages, and
SHA-256-checksums `rai`/`omni` for Windows (`x86_64-pc-windows-msvc`),
Linux (`x86_64-unknown-linux-gnu`), and macOS Apple Silicon
(`aarch64-apple-darwin`) on a `v*.*.*` tag push, publishing them as
GitHub Release assets alongside an aggregated `SHA256SUMS.txt`. Its
build/package/checksum logic has been validated locally — the exact
`cargo build --release`, archive, and checksum steps it runs were
executed by hand against a real build on this project's own Windows
machine, and the resulting archive was extracted and its binaries run
successfully — but the workflow itself has **not yet been exercised as
a live GitHub Actions run**, and no version has been tagged, so there is
nothing to actually download yet. `cargo install` (above) remains the
only verified installation path until a real tag is pushed and a real
release run is observed to succeed.

Once a release does exist, verify any downloaded archive before running
it:

```sh
# Linux/macOS
shasum -a 256 -c rai-<version>-<target>.tar.gz.sha256
# Windows (PowerShell)
Get-FileHash rai-<version>-<target>.zip -Algorithm SHA256
# compare against the matching line in SHA256SUMS.txt
```

Never run a downloaded binary whose checksum doesn't match.

## Verifying your installation

```sh
rai --version
rai doctor   # checks the Rust toolchain and every adapter's external tool requirements
```

`rai doctor` is the fastest way to confirm what's actually usable on your
machine before creating a project — it probes for Python/Node/Go/Gradle
etc. rather than assuming from `PATH` alone.

## Platform support for installation

| Platform | Status |
|---|---|
| Windows | Verified — this project's primary development environment. |
| Linux | `cargo install` is expected to work (nothing in the CLI's own build is Windows-specific), and CI builds and tests on `ubuntu-latest`, but this has not been independently verified on a developer's own Linux desktop machine outside CI. |
| macOS | Same as Linux: CI builds and tests on `macos-latest`, not independently verified outside CI on a developer machine. |

Per-adapter toolchain availability (Python/Node/Go/Android SDK/Gradle) is
a separate question from installing `rai` itself — see the README's
[Supported targets and languages](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#supported-targets-and-languages)
section and run `rai doctor` on your own machine.
