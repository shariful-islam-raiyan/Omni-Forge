# Testing guide

How OmniForge's own test suite is organized, how to run slices of it,
and how to add a new test that fits the existing patterns.

## Where tests live

- **Unit tests**, co-located with the code they test, inside each
  crate's `src/` (e.g. `crates/omni-core/src/graph.rs` has its own
  `#[cfg(test)] mod tests` block testing cycle detection). Run with
  `cargo test -p <crate-name>`.
- **Integration tests**, one file per `.rs` under each crate's
  `tests/` directory (e.g. `crates/omni-cli/tests/node_backend_adapter.rs`,
  `crates/omni-android-adapter/tests/compile.rs`). Each file compiles as
  its own separate test binary. Run a single file's tests with
  `cargo test -p <crate> --test <file-stem>`.
- **The adapter conformance suite**
  (`omni_adapter_api::conformance::check_manifest_invariants`) — not a
  separate test file, but a function every adapter's own test suite is
  expected to call at least once (checks manifest internal consistency:
  non-empty id/version/targets/operations, only known operation/kind
  names, a recognized protocol tag). See
  [docs/adapter-protocol.md](adapter-protocol.md#conformance).
- **Gated, real-toolchain end-to-end tests** — real but slow/
  environment-dependent, so they're skipped unless you explicitly opt
  in:
  - `OMNIFORGE_RUN_ANDROID_E2E=1` — `crates/omni-android-adapter/tests/compile.rs`'s
    `builds_a_real_apk_end_to_end` (a genuine Gradle invocation producing
    a real debug APK; needs a real Android SDK/JDK/Gradle).
  - `OMNIFORGE_RUN_BEVY_E2E=1` — `crates/omni-bevy-adapter/tests/compile.rs`
    (a genuine `cargo build` + launch of a real `.exe`).
  - Also referenced from `crates/omni-godot-adapter/tests/compile.rs`
    and `crates/omni-cli/src/commands/game.rs` for the equivalent
    Godot-side gating where applicable.

  ```sh
  OMNIFORGE_RUN_BEVY_E2E=1 cargo test -p omni-bevy-adapter
  ```

  (On Windows PowerShell: `$env:OMNIFORGE_RUN_BEVY_E2E=1; cargo test -p omni-bevy-adapter`.)

- **The real-browser suite** (`integration-tests/browser/`) — Playwright/
  Chromium, Node-based, **not** part of `cargo test` at all. See
  [docs/DEVELOPMENT_SETUP.md](DEVELOPMENT_SETUP.md#3-optional-the-real-browser-test-suite).
- **Documentation validation tests**, `crates/omni-cli/tests/doc_coverage.rs`
  (walks the real `clap` command tree and asserts every subcommand, at
  every depth, is mentioned in `docs/cli-reference.md`) and
  `crates/omni-cli/tests/doc_links.rs` (walks every `docs/*.md` + the
  root `README.md`, checks every relative link resolves to a real file,
  and every `#anchor` matches a real heading). If you add a CLI
  subcommand or a documentation cross-link, these are what catch a
  forgotten update — see each file's own doc comment for exactly what
  it checks and what it deliberately doesn't.
- **Fixture-driven tests**, against static files in `fixtures/` (valid
  and invalid `omni.yaml` examples used to test the loader/validator).

## Running tests

```sh
cargo test --workspace --no-fail-fast   # everything, let every test run even if one fails
cargo test -p omni-core                  # one crate's unit + integration tests
cargo test -p omni-cli --test doc_links  # one integration-test file
cargo test some_substring                # any test whose name contains this substring, across the workspace
```

`--no-fail-fast` is worth using locally — without it, `cargo test` stops
reporting after the first failing *binary*, which can hide a second,
unrelated failure elsewhere in the workspace.

## Adding a test for a new adapter

Follow an existing adapter test file's shape rather than inventing a new
one — they're deliberately structured alike so a reviewer already knows
how to read a new one. `crates/omni-cli/tests/node_backend_adapter.rs`
(and its sibling `go_backend_adapter.rs`, `typescript_backend_adapter.rs`,
`java_backend_adapter.rs`, `rust_backend_adapter.rs`) are white-box tests
that drive the real, embedded adapter script directly via
`omni_adapter_api::process::execute`/`ProcessAdapter`, not through the
compiled `rai` binary — this is why `omni-cli` exposes a `lib` target
(`omni_cli`, see [ADR 0004](decisions/0004-cli-lib-split.md)): so tests
can reach internal adapter wiring without environment tricks like
clearing `PATH` to simulate a missing toolchain.

The real pattern (abbreviated from `node_backend_adapter.rs`):

```rust
use omni_adapter_api::process::{execute, resolve_executable};
use omni_adapter_api::protocol::{AdapterRequest, Operation, PROTOCOL_VERSION};
use omni_adapter_api::{Adapter, BuildContext};
use omni_cli::adapters::node_backend; // the adapter under test
use tempfile::tempdir;

fn scaffold_greeter(root: &Path, greeting: &str, required: bool) {
    // writes a real component.yaml + source file + entry file into a
    // tempdir, exactly as a real project would have them on disk
}

fn adapter_manifest() -> AdapterManifest { /* the adapter's real manifest shape */ }
fn make_ctx(root: &Path) -> BuildContext { /* a real BuildContext pointing at the tempdir */ }

#[test]
fn full_round_trip_builds_a_real_runnable_package() { /* ... */ }
#[test]
fn missing_toolchain_is_reported_honestly() { /* ... */ }
#[test]
fn missing_required_input_fails_validation() { /* ... */ }
#[test]
fn unsupported_operation_is_rejected() { /* ... */ }
#[test]
fn unsafe_source_path_is_rejected() { /* ... */ }
#[test]
fn a_genuine_type_or_runtime_error_fails_the_build() { /* language-specific: a real TS2322, a real Go/Rust/Java compile error, etc. */ }
#[test]
fn adapter_manifest_is_conformant() {
    // calls omni_adapter_api::conformance::check_manifest_invariants
}
```

The minimum expected coverage for a new backend-language adapter, based
on every existing one: a full real round trip (build, then actually run
the compiled/interpreted output and check its real captured output), a
missing-toolchain path, a missing-required-input validation failure, an
unsupported-operation rejection, a path-safety rejection, a genuine
language-level error actually failing the build (not a stubbed check —
e.g. `typescript-backend`'s test asserts a real `TS2322` from a real
`tsc` run), and the conformance check. See
[docs/TESTING_NEW_INTEGRATIONS.md](TESTING_NEW_INTEGRATIONS.md) for the
complete, generalized checklist (adapters, platforms, CLI commands, and
core features each have their own expected coverage).

## What "Implemented" requires

Per [CONTRIBUTING.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/CONTRIBUTING.md) and [docs/roadmap.md](roadmap.md)'s
status vocabulary: a feature is not "Implemented" until a passing
automated test exercises the real thing — a real subprocess, a real
HTTP request, a real compiled binary — not a type that compiles or a
manifest entry with no code behind it. If your change can't be tested
this way yet (e.g. it depends on a toolchain not installed in CI), say
so explicitly in the PR and in any doc claim, rather than describing it
as done.
