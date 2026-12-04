# Architecture deep dive

[architecture.md](architecture.md) is the short version: layers, the
data-flow diagram, and the rationale for the big trade-offs. This
document goes one level deeper — real module lists, real trait
signatures, and the mechanics behind each layer — so a contributor can
navigate the source without guessing. Every claim below was checked
against the actual source at the time of writing; when this project's
code changes, this document can drift, so treat a mismatch with the
real source as this document being wrong, not the other way around.

## 1. Workspace and crate responsibilities

The root `Cargo.toml` defines an 11-member workspace:

| Crate | Responsibility |
|---|---|
| `omni-core` | Language-neutral project model: spec loading/validation, component discovery, dependency resolution, build cache, diagnostics, path safety, version provenance. Never parses application source code. |
| `omni-adapter-api` | The `Adapter` trait, the out-of-process execution engine, the long-lived dev-server process manager, the wire protocol types, and the adapter conformance checker. |
| `omni-web-adapter` | The `web-static` adapter: in-process template rendering, asset copying, SEO output. |
| `omni-android-adapter` | The `android-gradle` adapter: Android SDK/JDK/Gradle discovery, Gradle project generation, Kotlin templating, real Gradle invocation. |
| `omni-windows-adapter` | The `windows-desktop` adapter: Rust templating, real `rustc` invocation, running the compiled binary. |
| `omni-cli` | The `rai` binary (plus a `lib` target for white-box testing): command wiring, the build orchestrator, the unified dev runtime, adapter registration, the embedded `python-backend`/`node-backend`/etc. scripts. |
| `omni-game-api` | The `GameEngineAdapter` contract — deliberately separate from `omni-adapter-api::Adapter` (see §12). |
| `omni-godot-adapter` | The real Godot engine adapter: toolchain discovery, real `godot` CLI invocation. |
| `omni-unreal-adapter` | Unreal installation/`.uproject`/UAT discovery; every build-affecting operation reports `BLOCKED` (no Unreal install in the reference environment). |
| `omni-bevy-adapter` | The Bevy engine adapter — the only one verified end to end, since a Bevy project is a normal Cargo crate. |
| `omni-unity-adapter` | Unity detection/module/license-awareness; every build-affecting operation reports `BLOCKED` (no activated license in the reference environment). |

Workspace-level dependencies (`[workspace.dependencies]` in the root
`Cargo.toml`) are pinned once and inherited by every crate: `serde`,
`serde_json`, `serde_yaml`, `jsonschema` (schema validation, default
features off), `anyhow`/`thiserror`, `clap` (CLI parsing), `sha2`
(content-addressed hashing), `walkdir`, `chrono` (clock feature only),
`libc`, `ctrlc`, `zip` (deflate feature only). `[workspace.package]`
carries the single source of truth for `version` (currently `0.2.0`),
`edition`, `license`, and `rust-version` — every crate's own
`Cargo.toml` references these via `version.workspace = true` etc.
rather than repeating them.

## 2. Core architecture (`omni-core`)

`crates/omni-core/src/lib.rs` declares exactly these modules:

```rust
pub mod cache;
pub mod components;
pub mod diagnostics;
pub mod error;
pub mod fsutil;
pub mod graph;
pub mod loader;
pub mod paths;
pub mod resolver;
pub mod schema;
pub mod spec;
pub mod version;
```

- **`loader`** — reads and validates `omni.yaml` against its schema
  plus semantic rules.
- **`components`** — discovers and validates `component.yaml` files.
- **`resolver`** — chooses which component implementation serves which
  target, checking adapter capabilities before any dispatch (§7).
- **`graph`** — the dependency graph and cycle detection, with
  deterministic ordering.
- **`cache`** — the content-addressed local build cache (§8).
- **`paths`** — `safe_join`, `safe_join_resolving_symlinks`, `OutputDir`
  (§15).
- **`diagnostics`** — the `Diagnostic`/`Diagnostics`/`Severity` types
  every layer reports through (§14).
- **`schema`** — the registry of every `specs/*.schema.json` document
  and the validator that checks a document's own `schema:` tag against
  the right one.
- **`spec`** — the typed Rust structs for every document kind (project,
  component, adapter, build report, API contract, game project, project
  lock, ...).
- **`version`** — `FRAMEWORK_VERSION`/`framework_version_code()` (§13).
- **`error`** — the crate-wide `OmniError`/`Result` type.
- **`fsutil`** — filesystem helpers, including the symlink-skipping
  recursive copy the build cache uses.

The module header comment states the enforced rule plainly: *"This
crate must never parse application source code (JavaScript, Python,
Dart, Rust, COBOL, ...) to do ordinary orchestration — that belongs in
an adapter. It only understands the OmniForge specification documents."*

## 3. Adapter API and lifecycle (`omni-adapter-api`)

`crates/omni-adapter-api/src/lib.rs`'s modules:

```rust
pub mod adapter;      // the Adapter trait + supporting types
pub mod conformance;  // manifest invariant checks
pub mod devserver;    // long-lived process supervision
pub mod process;      // out-of-process execution engine
pub mod protocol;     // wire protocol types
```

The `Adapter` trait (`crates/omni-adapter-api/src/adapter.rs`), in full:

```rust
pub trait Adapter {
    fn manifest(&self) -> &AdapterManifest;
    fn validate(&self, ctx: &BuildContext) -> Diagnostics;
    fn compile(&self, ctx: &BuildContext) -> CompileOutput;
    fn dev_serve_plan(
        &self,
        _report: &TargetReport,
        _output_dir: &Path,
    ) -> Option<Result<DevServePlan, Diagnostic>> {
        None
    }
    fn test(&self, _ctx: &BuildContext) -> TestOutcome {
        TestOutcome::not_run()
    }
}
```

`dev_serve_plan` and `test` have default implementations — an adapter
only overrides them if its manifest declares the corresponding
capability. `BuildContext` (what every adapter receives) carries only
already-validated, already-resolved data: `project_root`, `target`,
`entry_path` (resolved and verified to exist if configured),
`output: OutputDir`, and `components: Vec<ResolvedComponent>`. An
adapter never sees unvalidated project configuration — the resolver
(§7) has already checked everything it needs to before an adapter
method is ever called.

Full reference for every method, the manifest schema, and the wire
protocol: [ADAPTER_API_REFERENCE.md](ADAPTER_API_REFERENCE.md).

## 4. In-process vs. out-of-process execution

- **In-process** (`web-static`, and `android-gradle`/`windows-desktop`'s
  own decision-making): the `Adapter` trait is implemented directly in
  Rust, compiled into the `rai` binary. No subprocess for the adapter's
  own logic — though `android-gradle`/`windows-desktop` still shell out
  to a *real external tool* (Gradle, `rustc`) via `process::run_tool`.
- **Out-of-process** (`python-backend`, `node-backend`,
  `typescript-backend`): wrapped in `ProcessAdapter`
  (`crates/omni-adapter-api/src/process.rs`), which speaks the versioned
  wire protocol to a spawned interpreter process. `process::execute`
  does one request/response round trip: stdin gets exactly one JSON
  line (the request), the parent closes stdin, and stdout must produce
  exactly one JSON line back (the response) — enforced against a
  `timeout`.

The orchestrator calls `.validate()`/`.compile()` on a
`Box<dyn Adapter + Send + Sync>` either way, with no branch for which
kind it has — this is the entire point of the trait.

## 5. Process isolation, environment handling, timeout behavior

Every real subprocess OmniForge spawns — whether an out-of-process
adapter (`process::execute`), a shelled-out external tool
(`process::run_tool`, used by `android-gradle` for Gradle and
`windows-desktop` for `rustc`), or a long-lived dev server
(`devserver::ManagedProcess`) — follows the same discipline:

1. **No shell.** Every spawn is `Command::new(executable).arg(...)` —
   an explicit executable and argument array, never a constructed shell
   string.
2. **Controlled working directory.** Always an already-validated path
   (the project root, or — for `android-gradle` — a scratch directory
   under `.omniforge/android-build/<target>/`, never a path derived
   from untrusted build input).
3. **Controlled environment.** `controlled_env()` calls `.env_clear()`
   then passes only a fixed allowlist: `PATH`, `SystemRoot`,
   `SystemDrive`, `TEMP`, `TMP`, `HOME`, `USERPROFILE`, `LocalAppData`,
   `OMNIFORGE_TSC_PATH`. `controlled_env_with(extra)` adds a small,
   explicit extra set on top (e.g. `JAVA_HOME`/`ANDROID_HOME` for
   Gradle) — never the parent's full environment, never secrets.
4. **Enforced timeout.** The parent spawns reader threads for
   stdout/stderr and polls the child with `try_wait()` in a loop; past
   the deadline, the child is killed and reaped
   (`E-ADAPTER-TIMEOUT`/the `run_tool` equivalent) — a hung or
   misbehaving process cannot block a build indefinitely.
5. **Protocol discipline is checked, never assumed** (out-of-process
   adapters only): an empty response, malformed JSON, a mismatched
   protocol version or request id, or an artifact path that resolves
   outside the output directory are each a specific `Diagnostic`, never
   a panic or an assumed success.

Full detail, including the exact allowlist and the dev-server's
graceful-then-hard-kill shutdown sequence: [security-model.md](security-model.md).

## 6. Project and component schemas

Every schema OmniForge reads is a JSON Schema draft-07 document under
`specs/*.json`, with an explicit `"$id"` and a `"schema"` property
pinned to a `const` string tag (e.g. `"omniforge.dev/project/v1"`) —
the exact tag a real document must declare. `project.schema.json`
requires `schema`/`project`/`targets`; `component.schema.json` requires
`schema`/`name`/`version`/`kind` (`kind` is an enum:
`ui`/`logic`/`service`/`library`/`tool`). See
[project-format.md](project-format.md) and
[component-specification.md](component-specification.md) for the full
field-by-field reference — this document only orients you to where the
schemas live and how they're tagged; see
[SCHEMA_AND_CONFIGURATION_GUIDE.md](SCHEMA_AND_CONFIGURATION_GUIDE.md)
for the complete list of all eleven schema documents.

## 7. Component resolution and dependency graphs

`omni_core::resolver::resolve(roots, target, ...)` resolves one
target's root components and everything they transitively depend on,
producing a `ResolvedBuildPlan` (`Vec<ResolvedComponent>` plus
diagnostics). Before any adapter method is ever called, the resolver
checks, per component:

- the referenced adapter id exists (`E-RESOLVE-NO-ADAPTER`);
- that adapter declares the requested target (`E-RESOLVE-CAPABILITY`);
- that adapter declares the component's kind (`E-RESOLVE-CAPABILITY`);
- that adapter declares the `compile` operation (`E-RESOLVE-CAPABILITY`).

`graph::DependencyGraph` provides cycle detection and a deterministic
topological order — a component dependency cycle is
`E-RESOLVE-CYCLE`, not a panic or infinite loop. Component composition
(`composes`, [ADR 0010](decisions/0010-component-composition-via-slots.md))
reuses this exact same cycle detector for composition cycles, rather
than inventing a second one.

## 8. Build scheduling and caching

See [BUILD_PIPELINE_GUIDE.md](BUILD_PIPELINE_GUIDE.md) for the full
per-target sequence and [caching.md](caching.md) for the cache-key
algorithm in detail. In short: one target's own build
(`orchestrator::build_target`) is sequential internally (resolve →
validate/compile → cache → verify → report); *across* independent
targets, `omni.yaml`'s `build.parallel: true` runs each target's build
on its own OS thread (`std::thread::scope`) — safe because the cache
and output directory are both scoped per target
(`.omniforge/cache/<target>/...`, `dist/<target>/...`).

## 9. Build reports and artifacts

`specs/build-report.schema.json` (`omniforge.dev/build-report/v1`)
requires `schema`/`project`/`timestamp`/`targets`/`status`. The overall
`status` (`success`/`failed`/`partial`) is *derived* from the
per-target statuses in `BuildReport::new` — never set independently, so
it structurally cannot drift from what actually happened. Every claimed
artifact is re-read from disk and hashed (SHA-256) before being trusted
— an adapter's say-so that a file exists is never sufficient on its
own (`E-BUILD-ARTIFACT-VERIFY` if the re-read fails).

## 10. CLI architecture

`crates/omni-cli/src/lib.rs` declares:

```rust
pub mod adapters;    // embedded out-of-process adapter scripts + manifests
pub mod commands;    // one module per subcommand
pub mod devrun;      // rai dev's orchestration
pub mod diag_print;  // consistent diagnostic rendering to stderr
pub mod http;        // the dev-mode static file server
pub mod orchestrator; // build_target: the real per-target build sequence
pub mod registry;    // the explicit, reviewed list of compiled-in adapters
```

The `Cli`/`Command` types (`clap::Parser`/`clap::Subcommand`) define
every real subcommand and flag — this is the structure
`crates/omni-cli/tests/doc_coverage.rs` walks directly to make sure
`docs/cli-reference.md` never falls out of sync with it. `omni-cli`
ships as a `lib` target (not bin-only) specifically so integration
tests can drive this wiring directly — see
[ADR 0004](decisions/0004-cli-lib-split.md).

## 11. Dev server and managed processes

`crates/omni-adapter-api/src/devserver.rs::ManagedProcess` is the real
process supervisor `rai dev` uses for any target whose adapter declares
a `dev` capability. It was promoted from what was originally a
test-only harness (`crates/omni-cli/tests/support/mod.rs`, which now
delegates to it). `stop(grace)` sends a platform-appropriate graceful
signal first (`SIGTERM` via `libc::kill` on Unix, `CTRL_BREAK_EVENT` via
`GenerateConsoleCtrlEvent` on Windows, scoped to the child's own process
group), waits up to `grace`, then falls back to a hard kill; `Drop`
always hard-kills and reaps if the process is somehow still alive, so a
panic in `omni-cli` cannot leak an orphan server. `omni-cli`'s own
`devrun` module builds every enabled target the same way every other
command does, then starts each successfully-built one serving — an
in-process adapter via the CLI's own static file server (`http`
module), a `dev`-capable adapter via `ManagedProcess`. Full behavior
(port selection, the `READY` line, Ctrl-C handling):
[dev-workflow.md](dev-workflow.md).

## 12. Game engine orchestration

`crates/omni-game-api`'s own module doc states the reasoning directly:
every existing adapter (`web-static`, `android-gradle`,
`windows-desktop`, the backend adapters) ultimately renders or compiles
one of OmniForge's own *components*. A real Godot or Unreal project is
not decomposed into components at all — it's a whole, engine-owned
project tree the engine understands end to end. Forcing that through
`omni-core`'s component resolver would mean inventing a fake component
just to satisfy a model that doesn't fit, so `GameEngineAdapter` is a
small, standalone trait, and `rai game *` commands call it directly,
driven by `omni.yaml`'s additive, optional `game.entry` field (pointing
at a `game.yaml`, `specs/game-project.schema.json`) — never routed
through `targets:` or the per-component build orchestrator. Full
picture: [game-development/overview.md](game-development/overview.md).

## 13. Version provenance and project lock files

`omni_core::version::FRAMEWORK_VERSION` is `env!("CARGO_PKG_VERSION")`
— never a second hardcoded literal. `framework_version_code()` derives
`MAJOR*1_000_000 + MINOR*1_000 + PATCH` from Cargo's own
`CARGO_PKG_VERSION_{MAJOR,MINOR,PATCH}` env vars at compile time, so it
cannot silently drift from `Cargo.toml`. `omni_core::spec::ProjectLock`
(`crates/omni-core/src/spec/project_lock.rs`) is the typed record
written to `omniforge.lock`: `schema`, `framework`, `cli`,
`framework_version`, `framework_version_code`,
`project_schema_version`, `created_at`, a locally-unique `project_id`
(SHA-256 of name + timestamp + PID + an in-process atomic counter,
truncated to 16 hex chars — deliberately not a UUID dependency),
`project_name`, `project_author`. `is_schema_supported()` is a plain
integer comparison (`project_schema_version <=
CURRENT_PROJECT_SCHEMA_VERSION`) — the mechanism `rai project
doctor`/`upgrade` use to detect a too-new schema without parsing a
version string. Full policy: [versioning.md](versioning.md).

## 14. Error handling and diagnostics

Every layer reports through `omni_core::diagnostics::Diagnostic`:
`code` (a stable `E-...`/`I-...` string), `severity`
(`Error`/`Warning`/`Info`), `message`, and optional `explanation`,
`file`, `line`, `component`, `target`, `suggestion`. This is a
deliberate design choice stated in the module doc comment: *"Every
user-facing failure in OmniForge should be representable as a
`Diagnostic` rather than an opaque string, so CLI output, build
reports, and (eventually) IDE integrations can rely on stable `code`
values."* The full, current table of codes and fixes lives in
[troubleshooting.md](troubleshooting.md) — not duplicated here, since
it changes as new adapters add their own codes.

## 15. Security boundaries and path safety

`omni_core::paths` states its own scope precisely in its module doc
comment: `safe_join` is **purely lexical** — it never calls
`fs::canonicalize` and cannot by itself detect a pre-existing symlink
placed inside `base`. Every *real write* goes through
`OutputDir::join`, which instead calls
`safe_join_resolving_symlinks` — walking the path one component at a
time and rejecting the join if any existing component is a symlink (or,
on Windows, any other reparse point, including an unprivileged
`mklink /J` junction) whose real target lies outside the canonical
root. This was verified with real adversarial tests (a real symlink, a
real Windows junction), not mocks. The one documented residual gap is a
TOCTOU race between this check and a subsequent `fs::write` — closing
that fully would need OS-level `openat`/`O_NOFOLLOW`-style resolution
this project does not implement; see
[security-model.md](security-model.md) for the complete, numbered
threat model and what's explicitly not implemented.

## Two architecture diagrams

Build data flow, extended with the game-engine path (which — as §12
explains — does **not** go through the same orchestrator):

```mermaid
flowchart TD
    A[omni.yaml] -->|load + validate| B(omni-core::loader)
    B --> C(omni-core::components::discover_components)
    C --> D(omni-core::resolver::resolve)
    D -->|ResolvedBuildPlan| E(orchestrator::build_target)
    E -->|cache hit?| F{BuildCache}
    F -->|yes: restore| G[dist/&lt;target&gt;/*]
    F -->|no, in-process| H(Adapter::compile — e.g. web-static)
    F -->|no, out-of-process| I(ProcessAdapter::compile)
    I -->|spawn + JSON over stdio| J[adapter script, e.g. python-backend]
    H -->|render + copy assets| G
    J --> G
    E -->|re-verify every reported artifact exists| K[dist/build-report.json]

    L[omni.yaml's game.entry] -.->|NOT via orchestrator| M(GameEngineAdapter)
    M -.->|real engine CLI, e.g. godot --headless| N[dist/game/&lt;platform&gt;/build-report.json]
```

Out-of-process adapter wire-protocol round trip:

```mermaid
sequenceDiagram
    participant O as orchestrator
    participant E as process::execute
    participant C as adapter child process

    O->>E: validate/compile request (BuildContext)
    E->>C: spawn (no shell, controlled env/cwd)
    E->>C: write one JSON line to stdin, then close stdin
    Note over C: adapter script runs its own<br/>validate/compile logic
    C->>E: one JSON line to stdout (AdapterResponse)
    E->>E: check protocol tag, request_id,<br/>artifact paths, timeout
    E->>O: parsed response, or a Diagnostic<br/>(timeout/malformed/mismatch/unsafe path)
```

## See also

- [architecture.md](architecture.md) — the shorter overview this
  document expands on.
- [ADAPTER_API_REFERENCE.md](ADAPTER_API_REFERENCE.md) — every trait
  method, manifest field, and wire-protocol message, precisely.
- [BUILD_PIPELINE_GUIDE.md](BUILD_PIPELINE_GUIDE.md) — the build
  sequence end to end with a worked trace.
- [SCHEMA_AND_CONFIGURATION_GUIDE.md](SCHEMA_AND_CONFIGURATION_GUIDE.md)
  — every schema document in one place.
- [security-model.md](security-model.md) — the complete threat model.
- [decisions/](decisions/README.md) — the ADRs behind every non-obvious
  trade-off mentioned above.
