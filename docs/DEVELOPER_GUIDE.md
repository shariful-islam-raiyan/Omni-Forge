# Developer guide

This is the entry point for anyone working on OmniForge's own source
code (as opposed to using `rai` to build a project). If you've never
touched this repository before, start here, then branch out into the
specialized guides below for the part you actually need.

## What you're looking at

OmniForge is a Cargo workspace. The root `Cargo.toml` lists every
member crate; `cargo build --workspace` / `cargo test --workspace`
operate on all of them at once. There is no separate build system for
the project's own source — it's built with Cargo like any other Rust
workspace (the fact that `rai` itself *orchestrates* other languages'
toolchains for projects it builds is a separate concern from how
OmniForge's own source is built).

## Workspace layout

```
crates/
  omni-core/            Language-neutral spec types, validation, component
                         discovery, dependency graph, resolver, build cache,
                         path-safety primitives. Never parses a target
                         language's source.
  omni-adapter-api/      The Adapter trait, the out-of-process execution
                         engine (process.rs), the long-lived dev-server
                         process manager (devserver.rs), the wire protocol
                         types, and the adapter conformance checker.
  omni-cli/              The `rai` binary (+ `omni`, a deprecated alias) and
                         a `lib` target (`omni_cli`) used for white-box
                         adapter tests. Command wiring, the build
                         orchestrator, the unified dev-process runtime.
  omni-web-adapter/      The `web-static` adapter (in-process template
                         rendering).
  omni-android-adapter/  The `android-gradle` adapter (real Gradle build).
  omni-windows-adapter/  The `windows-desktop` adapter (real `rustc` build).
  omni-game-api/         The `GameEngineAdapter` contract for game-engine
                         orchestration (a separate concern from the
                         `Adapter` trait above — see
                         docs/game-development/overview.md).
  omni-godot-adapter/    The Godot game-engine adapter.
  omni-unreal-adapter/   The Unreal game-engine adapter.
  omni-bevy-adapter/     The Bevy game-engine adapter.
  omni-unity-adapter/    The Unity game-engine adapter.
adapters/                Adapter *manifests* (`adapter.yaml`), and for
                         out-of-process adapters, their real scripts
                         (e.g. `adapters/python-backend/adapter.py`).
                         Embedded into the `rai` binary at compile time.
templates/basic/         What `rai create` scaffolds. Also embedded.
specs/                   Versioned JSON Schemas for every document
                         OmniForge reads or writes.
examples/                Complete, buildable example projects — the
                         project's own integration-test fixtures and
                         documentation at once.
integration-tests/browser/ The additive, Node-based, real-browser
                         (Playwright) E2E suite. Not part of `cargo test`.
fixtures/                Static valid/invalid omni.yaml fixtures for tests.
docs/                    Everything you're reading now, plus architecture,
                         ADRs (docs/decisions/), and the tutorial library
                         (docs/tutorials/).
```

For the full annotated tree (including per-example notes), see the
root [README.md's "Project structure" section](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#project-structure)
and [docs/REPOSITORY_MAP.md](REPOSITORY_MAP.md) for a file-by-file map of
what's safe to read first.

## Building and testing

```sh
git clone https://github.com/shariful-islam-raiyan/Omni-Forge.git
cd Omni-Forge
cargo build --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
bash scripts/verify.sh   # all of the above, plus end-to-end example builds
```

Full environment setup (per-adapter optional toolchains, what each test
needs) is in [docs/DEVELOPMENT_SETUP.md](DEVELOPMENT_SETUP.md). How this
repository's own test suite is organized, and how to add a test, is in
[docs/TESTING_GUIDE.md](TESTING_GUIDE.md). Debugging a failing build,
test, or adapter is in [docs/DEBUGGING_GUIDE.md](DEBUGGING_GUIDE.md).

## Understanding the architecture before changing it

Read, roughly in this order:

1. [docs/architecture.md](architecture.md) — the layering, in brief.
2. [docs/ARCHITECTURE_DEEP_DIVE.md](ARCHITECTURE_DEEP_DIVE.md) — the same
   ground, expanded, with the full request/response lifecycle.
3. [docs/ADAPTER_API_REFERENCE.md](ADAPTER_API_REFERENCE.md) — the
   `Adapter` trait and wire protocol in reference form.
4. [docs/BUILD_PIPELINE_GUIDE.md](BUILD_PIPELINE_GUIDE.md) — resolve →
   validate/compile → cache → verify → report.
5. [docs/SCHEMA_AND_CONFIGURATION_GUIDE.md](SCHEMA_AND_CONFIGURATION_GUIDE.md)
   — every document OmniForge reads/writes and how its schema works.

## Extending OmniForge

Each of these is a self-contained, task-specific guide — read only the
one that matches what you're doing:

- [docs/ADDING_A_LANGUAGE.md](ADDING_A_LANGUAGE.md) — a new backend
  language (the `python-backend`/`node-backend`/`go-backend` pattern).
- [docs/ADDING_AN_ADAPTER.md](ADDING_AN_ADAPTER.md) — the general case,
  of which "a new language" is one instance.
- [docs/ADDING_A_PLATFORM.md](ADDING_A_PLATFORM.md) — a new target
  platform (the `android-gradle`/`windows-desktop` pattern).
- [docs/ADDING_A_GAME_ENGINE.md](ADDING_A_GAME_ENGINE.md) — a new
  `GameEngineAdapter` (a different, parallel contract from `Adapter`).
- [docs/ADDING_A_CLI_COMMAND.md](ADDING_A_CLI_COMMAND.md) — a new `rai`
  subcommand or flag.
- [docs/ADDING_A_CORE_FEATURE.md](ADDING_A_CORE_FEATURE.md) — a change to
  `omni-core`/`omni-adapter-api` itself (the language-neutral layer).
- [docs/TESTING_NEW_INTEGRATIONS.md](TESTING_NEW_INTEGRATIONS.md) — what
  test coverage any of the above is expected to ship with.

## Project ground rules (read before your first PR)

See [CONTRIBUTING.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/CONTRIBUTING.md) for the short version. The
two rules that matter most structurally:

- **The core (`omni-core`, `omni-adapter-api`) stays language-neutral,
  permanently.** It never parses JavaScript/Python/Go/Dart/C++/GDScript
  source. If a feature needs that, it belongs in an adapter crate.
- **"Implemented" means a passing test exercises the real thing** (a
  real subprocess, a real HTTP request, a real compiled binary) — not a
  type that exists, a manifest entry, or a doc-only claim. See
  [docs/roadmap.md](roadmap.md)'s status vocabulary, used consistently
  across this project's documentation.

## Contributing a change

[docs/CONTRIBUTION_WORKFLOW.md](CONTRIBUTION_WORKFLOW.md) walks through
fork → branch → change → test → pull request end to end, including
GitHub's real permission model (a contributor without write access
always goes through a fork and a PR — no document can grant GitHub
write access by itself). [docs/MAINTAINERS_GUIDE.md](MAINTAINERS_GUIDE.md)
is the companion document for whoever reviews and merges that PR.
