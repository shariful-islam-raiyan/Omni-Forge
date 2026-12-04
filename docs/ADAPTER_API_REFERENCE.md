# Adapter API reference

A precise reference for the `Adapter` trait, the `adapter.yaml`
manifest schema, the out-of-process wire protocol, and the conformance
checker. For the narrative version (why this shape, what each piece is
for), see [architecture.md](architecture.md) and
[adapter-protocol.md](adapter-protocol.md) — this document is the
field-by-field/method-by-method lookup; those are the explanation.
If you're about to write a new adapter, read
[ADDING_AN_ADAPTER.md](ADDING_AN_ADAPTER.md) first for the step-by-step
workflow, then come back here for exact signatures.

## The `Adapter` trait

`crates/omni-adapter-api/src/adapter.rs`:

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

### `manifest(&self) -> &AdapterManifest`

Returns this adapter's identity and declared capabilities — see
"`adapter.yaml` manifest schema" below. The core checks this *before*
calling any other method; an adapter is never invoked for a
target/kind/operation it didn't declare (see
[adapter-protocol.md](adapter-protocol.md#capability-checks-before-any-operation-runs)).

### `validate(&self, ctx: &BuildContext) -> Diagnostics`

Must not write any files. Checks that `ctx` is something this adapter
can actually build: entry file parses, referenced components/assets
exist, inputs match declared interfaces. For an out-of-process adapter
this still means spawning the child process (there's no other way to
ask it anything) — with `operation: "validate"` in the wire request.

### `compile(&self, ctx: &BuildContext) -> CompileOutput`

Must only write inside `ctx.output`. Performs the real build. Returns
`CompileOutput { artifacts: Vec<Artifact>, diagnostics: Diagnostics }`.
Must return error-diagnostics rather than a successful-looking empty
result if the build could not be completed. For `ProcessAdapter`, the
orchestrator additionally re-verifies every artifact the adapter
*claims* to have written actually exists and is readable before
trusting the result (`E-BUILD-ARTIFACT-VERIFY` otherwise) — an
out-of-process adapter's say-so is never sufficient on its own.

### `dev_serve_plan(&self, report: &TargetReport, output_dir: &Path) -> Option<Result<DevServePlan, Diagnostic>>`

Default: `None`. Three possible returns, each meaning something
distinct (never conflated):

- **`None`** — this adapter has no dev-serve capability at all (e.g.
  `web-static`, whose "dev serving" is the CLI's own static file
  server, a different mechanism entirely — not this trait method).
- **`Some(Err(diagnostic))`** — `dev` *was* declared in the manifest,
  but this specific build's output doesn't satisfy the convention a
  plan requires (wrong artifact layout, no resolvable launcher).
  Surfaced as a real diagnostic, never silently treated as
  "not supported."
- **`Some(Ok(plan))`** — a ready-to-spawn `DevServePlan`.

`DevServePlan` fields: `executable: String`, `args: Vec<String>` (may
contain the literal placeholder `"{port}"`, substituted by the caller
once a concrete port is chosen), `cwd: PathBuf`, `ready: ReadyCheck`,
`ready_timeout: Duration`, `stop_grace: Duration`.

### `test(&self, ctx: &BuildContext) -> TestOutcome`

Default: `TestOutcome::not_run()`. Runs this adapter's own real test
capability, for an adapter whose manifest declares the `test`
operation. `TestOutcome { ran: bool, passed: bool, diagnostics:
Diagnostics }` — `ran: false` means the adapter looked for something
to test and genuinely found nothing (e.g. no sibling test file),
distinct from `ran: true, passed: false` (a real test executed and
failed). Callers must check
`manifest().capabilities.supports_operation("test")` before calling
this; the default honestly mirrors what a declaring adapter returns
when it finds nothing to test, so a caller that forgets the capability
check still gets a safe, non-misleading result.

## Supporting types

```rust
pub struct BuildContext {
    pub project_root: PathBuf,
    pub target: String,
    pub entry_path: Option<PathBuf>,  // resolved + verified to exist, if configured
    pub output: OutputDir,
    pub components: Vec<ResolvedComponent>,
}

pub struct Artifact {
    pub relative_path: String,
    pub absolute_path: PathBuf,
}

pub struct CompileOutput {
    pub artifacts: Vec<Artifact>,
    pub diagnostics: Diagnostics,
}
```

`BuildContext` is built by the orchestrator from already-validated,
already-resolved data — an adapter never sees raw, unvalidated project
configuration.

## `adapter.yaml` manifest schema (`specs/adapter.schema.json`)

Schema tag: `omniforge.dev/adapter/v1`. Required top-level fields:
`schema`, `id`, `version`, `protocol`, `capabilities`.

| Field | Type | Notes |
|---|---|---|
| `id` | string, pattern `^[a-z][a-z0-9-]*$` | e.g. `web-static`, `python-backend`, `android-gradle` |
| `version` | string, semver pattern | this adapter's own version, independent of the framework version |
| `protocol` | enum: `in-process/v1` \| `out-of-process/v1` | which execution style this adapter uses |
| `capabilities.languages` | array of strings | free-form (e.g. `["python3"]`) |
| `capabilities.component_kinds` | array, enum of `ui`/`logic`/`service`/`library`/`tool` | which component kinds this adapter can build |
| `capabilities.targets` | array of strings | which `targets.<name>` entries this adapter can serve (e.g. `["backend"]`) |
| `capabilities.operations` | array, enum of `discover`/`validate`/`resolve`/`compile`/`bundle`/`package`/`test`/`run`/`debug`/`inspect` | the resolver refuses to dispatch any operation not listed here |
| `capabilities.requires` | array of strings (optional) | external tool requirement names (e.g. `"python3"`), expanded into real candidate executables by `process::known_aliases` |
| `dev` | object (optional) | `args`, `ready_stdout_prefix`, `ready_timeout_ms`, `stop_grace_ms` — see [adapter-protocol.md](adapter-protocol.md#dev-serve-capability-adapteryamls-optional-dev-block) |

`additionalProperties: false` everywhere in this schema — an unknown
field is a validation error, not silently ignored.

The `Operation` enum includes three reserved variants —
`run`/`debug`/`inspect` — that no shipped adapter declares today and
that the core does not yet dispatch anywhere; they exist in the schema
as a forward-compatible placeholder, not as working functionality.

## The out-of-process wire protocol

`protocol::PROTOCOL_VERSION = "omniforge.dev/adapter-protocol/v1"`.
Request (one JSON line to the child's stdin, then stdin is closed):

```jsonc
{
  "protocol": "omniforge.dev/adapter-protocol/v1",
  "request_id": "1234-567890",
  "operation": "compile",          // "validate" or "compile" today
  "project_root": "/abs/path",
  "target": "backend",
  "component": "svc.greeter",
  "source_files": ["/abs/path/lib/components/svc.greeter/service.py"],
  "entry_path": "/abs/path/backend/service.json",
  "output_dir": "/abs/path/dist/backend",
  "config": { "components": [ /* ... */ ] },
  "timeout_ms": 30000
}
```

Response (one JSON line read from the child's stdout):

```jsonc
{
  "protocol": "omniforge.dev/adapter-protocol/v1",
  "request_id": "1234-567890",   // must echo the request's id exactly
  "status": "ok",                 // "ok" | "error"
  "diagnostics": [ /* Diagnostic objects */ ],
  "artifacts": ["app/service.py", "run-config.json", "output.txt"]
}
```

`entry_path` is resolved to an absolute path by the core (via
`safe_join`), but its *contents* are never parsed by `omni-core` —
only by the adapter itself. See
[adapter-protocol.md](adapter-protocol.md#the-wire-protocol-real-in-use-by-python-backend)
for the complete set of rejection rules `process::execute` enforces
(empty response, malformed JSON, version mismatch, request-id
mismatch, unsafe artifact path) and their exact error codes.

## The conformance checker

`crates/omni-adapter-api/src/conformance.rs`:

```rust
pub fn check_manifest_invariants(adapter: &dyn Adapter) -> Vec<String>;
pub fn check_manifest(m: &AdapterManifest) -> Vec<String>;
```

Both return a list of violations — an adapter is conformant iff the
list is empty. `check_manifest_invariants` takes a live `&dyn Adapter`
(what a shipped adapter's own test suite calls); `check_manifest`
checks a bare `AdapterManifest` value directly, which is what `rai
adapter validate <path>` uses against a manifest read from disk with
no `Adapter` implementation attached at all. The checks cover internal
consistency: non-empty id/version/targets/operations, only known
operation/kind names, and a known protocol tag. Every shipped adapter's
own test suite calls `check_manifest_invariants` — a new adapter should
too (see [ADDING_AN_ADAPTER.md](ADDING_AN_ADAPTER.md)).

## See also

- [ARCHITECTURE_DEEP_DIVE.md](ARCHITECTURE_DEEP_DIVE.md) — how this
  trait fits into the rest of the system.
- [adapter-protocol.md](adapter-protocol.md) — the narrative
  explanation, including the dev-serve convention and the third-party
  trust policy (not yet implemented).
- [security-model.md](security-model.md) — exactly what process
  isolation does and does not provide here.
- [ADDING_AN_ADAPTER.md](ADDING_AN_ADAPTER.md) — the step-by-step
  workflow for writing a new one.
