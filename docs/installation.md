# Installation

The authoritative, kept-up-to-date installation instructions live in the
README's [Installation](../README.md#installation) section — this page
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

**Not published yet.** There is no tagged release and no GitHub Releases
artifact today — `cargo install` (above) is the only verified
installation path. This will be revisited once there's a release to
build binaries from; see [versioning.md](versioning.md) and
`ROADMAP.md`.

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
[Supported targets and languages](../README.md#supported-targets-and-languages)
section and run `rai doctor` on your own machine.
