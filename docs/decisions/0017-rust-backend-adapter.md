# ADR 0017: A real Rust adapter (`rust-backend`), compiling to a native executable

## Status
Accepted.

## Context
Rust was explicitly named as a mandatory language adapter, and is already
this entire project's own hard dependency (`rust-toolchain.toml`) — the
one language adapter that needed no new toolchain install or CI runner
change to verify for real. Architecturally it is the same shape as
`go-backend`: compiles to a real, standalone native executable with no
runtime needed to execute it, rather than being interpreted like
`node-backend`/`typescript-backend`/`python-backend`.

## Decision
`rust-backend` (`adapters/rust-backend/adapter.js`) keeps the same outer
shape as `go-backend` — a Node.js wire-protocol script, since
`ProcessAdapter`'s launcher still needs an interpreter to run the adapter
*script itself* — but `validate`/`compile` both invoke a real `rustc`
directly on a single `.rs` source file (no `cargo`/`Cargo.toml`, matching
`go-backend`'s one-source-file-per-component granularity):
`validate` runs `rustc --emit=metadata` to a discarded temp path (a
genuine type/borrow-check that writes no runnable binary, honoring the
`Adapter` trait's "`validate()` must not write any files" contract the
same way `go-backend`'s discarded temp build and `typescript-backend`'s
`tsc --noEmit` do); `compile` runs `rustc -O -o <binary> <source>`
directly into this build's `app/` output, then **executes that binary
directly** — no interpreter involved in running the component's own code,
same as `go-backend`. Proven non-negotiably real by a dedicated test
(`crates/omni-cli/tests/rust_backend_adapter.rs::
a_genuine_type_error_fails_both_validate_and_compile`): a real type error
(a string literal assigned to an `i32`) fails the build with a genuine
`rustc` diagnostic.

`rustc` itself is not listed under `adapter.yaml`'s `requires:` (only
`node`, for the wire-protocol script) — the same reasoning
`go-backend`'s adapter.yaml documents for not listing `go`: `rustc` is
already checked separately and unconditionally by `omni doctor`'s
top-level "Rust toolchain" line, since every OmniForge build needs it
regardless of which adapters are in use.

The component's own source file (`examples/hello-rust/lib/components/
svc.greeter/service.rs`) is deliberately dependency-free: a single file
compiled directly by `rustc`, with no `cargo`/`Cargo.toml`, has no package
manager step to pull in `serde_json`, so it hand-rolls the handful of
lines of JSON field extraction its own known `run-config.json` shape
needs rather than reaching for a dependency a single source file can't
declare. This is a deliberate scope choice for the current "one `.rs`
file per component" granularity, not an oversight — a future
`Cargo.toml`-aware mode (a whole crate as the component source, with real
dependencies) is a natural extension, not attempted in this milestone,
exactly as ADR 0015 notes for Go's `GO111MODULE=off` single-file scope.

No `dev:` block is declared, for the identical reason `go-backend`
documents: the generic dev-serve convention assumes the same launcher
that runs the adapter's own wire-protocol script also runs the build
output, which is false for a compiled native binary that must be
executed directly as its own process.

## Consequences
- A fifth backend-style adapter reuses the wire protocol unchanged for
  its outer layer, while — like `go-backend` — being architecturally
  distinct in its inner layer (compile-to-native vs. interpret).
- Unlike every other new-toolchain adapter this project has added
  (`go-backend` needed `winget install`; a hypothetical C/C++/Java/
  Kotlin/Dart/Swift/COBOL adapter needs a toolchain this machine doesn't
  have at all), `rust-backend` needed zero new installation and zero new
  CI configuration: `rustc` is already present everywhere this project's
  own CI matrix (`ubuntu-latest`/`windows-latest`/`macos-latest`) already
  installs the Rust toolchain for the core workspace itself.
- `examples/hello-rust` is real, buildable, and its artifact (a genuine
  native PE32+ executable on this Windows development machine, confirmed
  directly with `file`, not merely assumed from a successful exit code)
  was inspected directly.
- `rust-backend`'s behavior on macOS/Linux is implemented the same way
  (platform-conditional executable naming, no Windows-specific
  verbatim-path special-casing needed beyond what every other adapter
  already handles) but is verified for real only by this project's own
  CI matrix running on those OSes, not on this development machine
  itself — flagged the same honest way every other adapter's macOS/Linux
  gap is flagged.
