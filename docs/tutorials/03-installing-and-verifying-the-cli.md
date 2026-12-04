# 03. Installing and verifying the RAI CLI

## Purpose and expected outcome

Install the `rai` binary and confirm it works on your machine before
creating a project.

## Prerequisites

- Completed [02. Installation and environment requirements](02-installation-and-requirements.md)
  — specifically, a working Rust/Cargo install.

## Step 1: install

The recommended path (no manual `git clone` needed):

```sh
cargo install --git https://github.com/shariful-islam-raiyan/Omni-Forge --branch main omni-cli
```

This compiles the `omni-cli` package (and, with it, `omni-core`/
`omni-adapter-api`/`omni-web-adapter`) and installs the resulting `rai`
binary to Cargo's install root (`~/.cargo/bin` by default).

Alternatives (functionally identical, useful if you want to inspect or
modify the source first):

```sh
git clone https://github.com/shariful-islam-raiyan/Omni-Forge.git
cd Omni-Forge
cargo install --path crates/omni-cli
```

or, to try it without installing anything permanently:

```sh
cd Omni-Forge
cargo run -p omni-cli -- --version
```

There are **no prebuilt binaries / GitHub Releases yet** — building
from source via Cargo is the only verified installation path today.
See the README's [Installation section](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#installation)
for the full detail, including the "two binaries" note (`rai` is
primary; `omni` is kept as a deprecated, identical-behavior alias — see
[docs/migration-omni-to-rai.md](../migration-omni-to-rai.md)).

## Step 2: verify

```sh
rai --version
```

Expected result: prints the installed CLI's version (matching the
`[workspace.package] version` in the repository's root `Cargo.toml` at
the commit you built from) and exits 0.

```sh
rai --help
```

Expected result: prints usage for the whole CLI — every top-level
subcommand (`create`, `check`, `adapter`, `doctor`, `build`, `dev`,
`test`, `package`, `clean`, `seo`, `game`, `project`).

```sh
rai doctor
```

Expected result: checks your local Rust toolchain and every built-in
adapter's declared external tool requirement, actually invoking each
one (trying every known alias — e.g. `python3`/`python`/`py`) rather
than assuming from `PATH` alone. Run this now, before creating a
project, so you know up front which targets your machine can actually
build. See [docs/cli-reference.md](../cli-reference.md#rai-doctor).

## Common errors

- **`rai: command not found`**: Cargo's install root isn't on your
  `PATH`. Check with `cargo install --list` to confirm `omni-cli` is
  listed, then verify `~/.cargo/bin` (or your platform's equivalent) is
  on `PATH`.
- **Compilation failures during `cargo install`**: almost always a
  Rust toolchain version mismatch — check
  [`rust-toolchain.toml`](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/rust-toolchain.toml) for the toolchain
  this project pins, and `rustup update` if yours is older.

## Where to go next

- [04. Creating your first project](04-creating-your-first-project.md)
- [docs/cli-reference.md](../cli-reference.md) for the complete,
  per-command reference once you want detail beyond what these
  tutorials cover.

## Support status

`cargo install --git`/`--path` and every command shown above are
**Verified** — this is literally how this project's own maintainers
install and smoke-test the real `rai.exe` binary, including from a
plain copy of the repository placed in an unrelated directory (see the
README's Installation section for that exact verification claim).
