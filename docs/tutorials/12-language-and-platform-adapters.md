# 12 — Language and platform adapters

## Purpose and expected outcome

Understand what an adapter actually is, the three implementation
styles that exist today, and which real adapter backs each target.
This tutorial prepares you to read any adapter's source confidently.

## Prerequisites

- [09 — Understanding the OmniForge architecture](09-omniforge-architecture.md)

## What an adapter is

An adapter is the thing that turns a resolved component into real
output for one target, by calling a real toolchain. Every adapter
implements the same Rust trait (`crates/omni-adapter-api/src/adapter.rs`):

```rust
pub trait Adapter {
    fn manifest(&self) -> &AdapterManifest;
    fn validate(&self, ctx: &BuildContext) -> Diagnostics;
    fn compile(&self, ctx: &BuildContext) -> CompileOutput;
    fn dev_serve_plan(&self, report: &TargetReport, output_dir: &Path)
        -> Option<Result<DevServePlan, Diagnostic>>;
}
```

The build orchestrator calls `.validate()`/`.compile()` on a
`Box<dyn Adapter + Send + Sync>` without knowing or caring which
implementation style is underneath — that's the entire point of the
trait.

## The three implementation styles

| Style | How it works | Example |
|---|---|---|
| **In-process** | Implements the trait directly in Rust, compiled into the `rai` binary. No subprocess at all. | `web-static` — renders `{{field}}` templates directly as Rust code. |
| **Out-of-process** | Wrapped in a generic `ProcessAdapter` that spawns a real interpreter and speaks a versioned JSON protocol over stdin/stdout. | `python-backend`, `node-backend`, `typescript-backend` |
| **In-process, shelling out to a real external build tool** | The adapter's decision-making is in-process Rust (registered as `in-process/v1`, like `web-static`), but it genuinely invokes a real external tool that does *not* speak OmniForge's own protocol. | `android-gradle` (shells out to Gradle), `go-backend`/`rust-backend`/`java-backend`/`windows-desktop` (shell out to `go build`/`rustc`/`javac`/`rustc`) |

`ProcessAdapter` itself has **zero language-specific code** — this was
proven concretely, not just claimed: `node-backend`, `typescript-backend`,
`go-backend`, and `rust-backend` were all added with **zero changes**
to `omni-adapter-api`'s public surface. See
[ADR 0012](../decisions/0012-node-backend-adapter.md),
[ADR 0015](../decisions/0015-go-backend-adapter.md), and
[ADR 0017](../decisions/0017-rust-backend-adapter.md).

## Every real adapter today

| Target | Adapter | Style | Status |
|---|---|---|---|
| `web` | `web-static` | In-process | Implemented |
| `backend` | `python-backend` | Out-of-process | Implemented |
| `backend` | `node-backend` | Out-of-process | Implemented (Windows verified) |
| `backend` | `typescript-backend` | Out-of-process | Implemented (Windows verified) |
| `backend` | `go-backend` | Shells out to `go build` | Implemented (Windows verified) |
| `backend` | `rust-backend` | Shells out to `rustc` | Implemented |
| `backend` | `java-backend` | Shells out to `javac`/`java` | Implemented (Windows verified) |
| `android` | `android-gradle` | Shells out to Gradle | Implemented (Windows verified) |
| `windows` | `windows-desktop` | Shells out to `rustc` | Implemented (Windows verified) |

A component picks its adapter for a target explicitly, in
`component.yaml`'s `implementations.<target>.adapter` field — nothing
is auto-selected by file extension or convention.

## Checking what's available on your machine

```sh
rai adapter list --json
rai doctor
```

`rai adapter list` enumerates every adapter compiled into this
binary, its protocol tag (`in-process/v1` or `out-of-process/v1`),
and its declared capabilities. `rai doctor` actually invokes each
adapter's required external tool (trying every known alias, e.g.
`python3`/`python`/`py`) and reports honestly whether it's really
available — it never assumes from `PATH` alone.

## Validating a manifest without running it

```sh
rai adapter validate <path-to-adapter.yaml-or-its-directory>
```

Checks schema validity and conformance invariants only — it does not
register, load, or execute the adapter. Useful while developing a new
one (see [37 — Creating a custom adapter](37-creating-a-custom-adapter.md)).

## Common errors

| Code | Cause |
|---|---|
| `E-BUILD-ADAPTER-UNAVAILABLE` | The adapter named in `component.yaml` isn't compiled into this CLI build. |
| `E-RESOLVE-NO-ADAPTER` | The adapter id referenced doesn't exist at all. |
| `E-RESOLVE-CAPABILITY` | The adapter exists, but doesn't declare this target, kind, or operation. |
| `E-ADAPTER-TOOLCHAIN-MISSING` | None of an out-of-process adapter's launcher candidates could be started. |

## Related tutorials and references

- [13 — Adapter capabilities](13-adapter-capabilities.md)
- [24 — The Python adapter](24-the-python-adapter.md), [25 — Node.js and JavaScript integration](25-nodejs-and-javascript-integration.md)
- [37 — Creating a custom adapter](37-creating-a-custom-adapter.md)
- [docs/architecture.md](../architecture.md), [docs/adapter-protocol.md](../adapter-protocol.md)
- [README.md's adapter architecture and extension guide](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#adapter-architecture-and-extension-guide)
