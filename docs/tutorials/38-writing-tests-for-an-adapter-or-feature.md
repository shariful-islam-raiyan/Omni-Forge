# 38. Writing tests for an adapter or feature

## Purpose and expected outcome

Understand how this repository's own test suite is organized, so you
can add a test that actually fits the existing pattern instead of
inventing a new one.

## Prerequisites

- [37. Creating a custom adapter](37-creating-a-custom-adapter.md)
- A local clone with `cargo test --workspace` already passing (see
  [03. Installing and verifying the RAI CLI](03-installing-and-verifying-the-cli.md)).

## Where tests live

- **Unit tests** — inside each crate's own `src/` files (e.g.
  `crates/omni-core/src/paths.rs`, `cache.rs`, `graph.rs`, `loader.rs`,
  `schema.rs`, `resolver.rs`). Test the smallest unit that makes sense
  in isolation (a path-safety check, a cache-key computation, a schema
  validation rule).
- **Integration tests** — `crates/<crate>/tests/*.rs`, one file per
  concern (e.g. `crates/omni-cli/tests/node_backend_adapter.rs`,
  `crates/omni-cli/tests/dev_lifecycle.rs`,
  `crates/omni-cli/tests/seo_check.rs`). These drive real behavior: a
  real subprocess, a real HTTP request, a real compiled binary.
- **Adapter conformance** — every adapter's test suite calls
  `omni_adapter_api::conformance::check_manifest_invariants` at least
  once (see [37. Creating a custom adapter](37-creating-a-custom-adapter.md)).
- **Gated end-to-end tests** — some tests need a real, heavy external
  toolchain (a real Gradle build, a real Bevy compile) and are gated
  behind an environment variable so they don't silently run (and
  silently skip) in every CI job:
  - `OMNIFORGE_RUN_ANDROID_E2E=1` — the real Gradle→APK build
    (`crates/omni-android-adapter/tests/compile.rs::builds_a_real_apk_end_to_end`).
  - `OMNIFORGE_RUN_BEVY_E2E=1` — the real Bevy `cargo build`/launch test.
- **Real-browser E2E** — `integration-tests/browser/` (Playwright/
  Chromium), additive, outside `cargo test` entirely. See its own
  README.

## The white-box pattern for out-of-process adapters

Testing a missing-toolchain failure deterministically, without relying
on OS-dependent `PATH` tricks, is why `omni-cli` exposes a `lib` target
(`omni_cli`) alongside its `rai` binary (see
[ADR 0004](../decisions/0004-cli-lib-split.md)). A real example, from
`crates/omni-cli/tests/node_backend_adapter.rs`:

```rust
use omni_adapter_api::process::{execute, resolve_executable};
use omni_adapter_api::protocol::{AdapterRequest, Operation, PROTOCOL_VERSION};
use omni_adapter_api::{Adapter, BuildContext};
use omni_cli::adapters::node_backend;
// ...

fn node_candidates() -> Vec<String> {
    vec!["node".to_string(), "nodejs".to_string()]
}
```

This drives the real, embedded adapter script directly via
`omni_adapter_api::process::execute`, not through the compiled `rai`
binary — letting the test pass a deliberately bogus candidate list
(e.g. `vec!["definitely-not-a-real-node-xyz123".into()]`) to simulate a
missing toolchain deterministically, rather than trying to hide the
real interpreter from the test process via environment manipulation
(which behaves differently across operating systems and would be
flaky).

## What "tested" means in this project

Every test asserts on real behavior: actual files on disk, actual
process exit codes, actual subprocesses spawned, actual stderr content
— never mocked internals. For example, the web adapter's tests assert
on the *rendered HTML bytes* (an HTML-unsafe title really does come out
escaped); the backend adapter tests assert on the *captured stdout of a
real interpreter that really ran*.

## Adding a test for a new adapter

1. Mirror an existing adapter's test file for the same implementation
   style (e.g. copy `node_backend_adapter.rs`'s structure for a new
   out-of-process adapter).
2. Cover, at minimum: a full round trip (real execution, real
   artifacts), a missing-toolchain simulation, a missing-required-input
   failure, an unsupported-operation rejection, an unsafe-path
   rejection, a genuine compile/type error (if your language has a
   compile step), and adapter conformance.
3. If your adapter needs a heavy external toolchain not every
   contributor/CI runner has, gate the real end-to-end test behind a
   new `OMNIFORGE_RUN_<NAME>_E2E` environment variable, following the
   Android/Bevy precedent — never make a slow/heavy-dependency test run
   unconditionally in the default `cargo test --workspace` suite.

## Common errors

- **A new test is flaky across OSes** — check whether it depends on
  `PATH` manipulation to simulate a missing tool; prefer the
  deterministic-bogus-candidate pattern above instead.
- **Forgetting to gate a heavy E2E test** — it will silently slow down
  (or fail on CI runners without the toolchain) every contributor's
  default `cargo test --workspace` run.

## Related tutorials

- [37. Creating a custom adapter](37-creating-a-custom-adapter.md)
- [39. Debugging, troubleshooting, and CI workflows](39-debugging-troubleshooting-and-ci.md)
- [docs/TESTING_GUIDE.md](../TESTING_GUIDE.md) — the deeper developer-guide version of this tutorial.
