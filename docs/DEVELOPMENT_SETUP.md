# Development environment setup

This is the complete, step-by-step setup for working on OmniForge's own
source code. If you only want to *use* `rai` to build a project, see the
root [README.md's Installation section](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#installation)
instead — this document is for contributors building OmniForge itself.

## 1. Always required: Rust

OmniForge is a Cargo workspace. You need a stable Rust toolchain —
check [`rust-toolchain.toml`](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/rust-toolchain.toml) at the repository
root for the exact channel this project pins. Install via
[rustup.rs](https://rustup.rs) if you don't already have it.

```sh
git clone https://github.com/shariful-islam-raiyan/Omni-Forge.git
cd Omni-Forge
cargo build --workspace
```

This alone is enough to build `rai`, run most unit tests, and work on
`omni-core`, `omni-adapter-api`, or the `web-static` adapter — none of
these need anything beyond Rust.

## 2. Optional, per-feature toolchains

You only need these if you're working on (or running the tests for) the
specific adapter that depends on them. Install only what you need.

| Toolchain | Needed for | How `rai doctor` checks it |
|---|---|---|
| Python 3 (`python3`/`python`/the Windows `py` launcher) | `python-backend` adapter, `examples/hello-backend`, `examples/hello-fullstack` | Tries each launcher name in order; reports which one (if any) resolved. |
| Node.js 18+ (`node`/`nodejs`) | `node-backend`, `typescript-backend` adapters, `examples/hello-node`, `examples/hello-typescript`, and the real-browser suite (see below) | Same alias-resolution pattern. |
| Go | `go-backend` adapter, `examples/hello-go` | Looks for `go` on `PATH`. |
| A JDK (`javac` + `java`) | `java-backend` adapter, `examples/hello-java`; also required transitively by the Android toolchain below | Looks for `javac`/`java` on `PATH` or `JAVA_HOME`. |
| Android SDK (platform + build-tools) + JDK + a discoverable Gradle | `android-gradle` adapter, `examples/hello-android` | Reports the exact SDK/JDK/Gradle paths found, or exactly which is missing — see [ADR 0011](decisions/0011-android-gradle-adapter.md) for the discovery order. |
| Godot / Unity / Unreal Engine binaries | The corresponding `rai game *` engine adapter's *real build/export* path | `rai game doctor` / `rai game engines` report real installed-vs-missing status per engine — these are NOT required to build `rai` itself or to run the adapters' structural-validation code. |

Rust itself already satisfies `rust-backend` and the `bevy` game-engine
adapter — neither needs a toolchain beyond what step 1 already installed.

After installing anything above, verify it from inside any `rai`
project (or run `rai doctor` with no project for the Rust-toolchain-only
checks):

```sh
rai doctor
```

This actually invokes each toolchain rather than just checking `PATH` —
see [docs/cli-reference.md](cli-reference.md#rai-doctor).

## 3. Optional: the real-browser test suite

`integration-tests/browser/` is an additive Playwright/Chromium suite,
**not** run by `cargo test` or `scripts/verify.sh`. Needs Node.js 18+:

```sh
cd integration-tests/browser
npm install
npx playwright install chromium
npm test
```

You only need this if you're touching `rai dev`, the full-stack example,
or anything that affects what a real browser receives. See
[its README](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/integration-tests/browser/README.md).

## 4. Running the project's own checks

```sh
cargo build --workspace
cargo test --workspace --no-fail-fast
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
bash scripts/verify.sh   # fmt + clippy + tests + end-to-end example builds
```

Some tests are gated behind an environment variable because they invoke
a real, slow, or environment-specific toolchain (a real Gradle build, a
real Bevy `cargo build`+launch) — they're skipped by default so
`cargo test --workspace` stays fast and doesn't require every optional
toolchain. See [docs/TESTING_GUIDE.md](TESTING_GUIDE.md) for the exact
gated tests and how to opt into them.

## 5. Editor / IDE setup

There is no repository-specific editor configuration committed (no
`.vscode/`, no custom `rust-analyzer.toml`) — any standard Rust-aware
editor setup (VS Code + rust-analyzer, RustRover, Neovim + rust-analyzer)
works out of the box against this workspace's `Cargo.toml`. If your
editor supports Cargo workspaces, open the repository root, not an
individual crate directory, so cross-crate navigation works.

## 6. Ground rules before you start changing things

Read [CONTRIBUTING.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/CONTRIBUTING.md) — short, and covers the two
rules that affect how you'll structure any change: the core stays
language-neutral, and nothing is "Implemented" without a passing test.
See [docs/DEVELOPER_GUIDE.md](DEVELOPER_GUIDE.md) for where to go next.
