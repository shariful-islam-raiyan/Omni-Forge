# 37. Creating a custom adapter

## Purpose and expected outcome

Walk through the real, current workflow for adding a new adapter to
OmniForge — understanding exactly what today's architecture requires,
not a simplified version of it. By the end you'll know which of the
three adapter styles fits your use case and what steps actually exist
today versus what's still missing (there is, for example, no scaffolded
"Adapter SDK" crate or `rai adapter create` command yet).

## Prerequisites

- [12. Language and platform adapters](12-language-and-platform-adapters.md)
- [13. Adapter capabilities](13-adapter-capabilities.md)
- Familiarity with Rust if you're writing an in-process adapter.

## The `Adapter` trait (what every adapter implements)

```rust
pub trait Adapter {
    fn manifest(&self) -> &AdapterManifest;
    fn validate(&self, ctx: &BuildContext) -> Diagnostics;
    fn compile(&self, ctx: &BuildContext) -> CompileOutput;
    fn dev_serve_plan(&self, report: &TargetReport, output_dir: &Path)
        -> Option<Result<DevServePlan, Diagnostic>>;  // default: None
}
```

- `validate()` must not write any files — diagnostics only.
- `compile()` must only write inside `ctx.output`.
- `BuildContext` is built by the orchestrator from already-validated,
  already-resolved data — an adapter never sees unvalidated project
  configuration.

See [docs/adapter-protocol.md](../adapter-protocol.md) for the complete
reference, including the exact wire protocol an out-of-process adapter
speaks.

## Choosing an implementation style

| Style | Example | When to use it |
|---|---|---|
| **In-process** | `web-static` | Your adapter's logic is itself Rust and needs no external toolchain at all. |
| **Out-of-process** (via `ProcessAdapter`, speaking OmniForge's own JSON wire protocol) | `python-backend`, `node-backend` | You're wrapping a real interpreter/toolchain as a separate process that can speak the versioned protocol. |
| **In-process, shelling out to a real external tool** (via `omni_adapter_api::process::run_tool`) | `android-gradle`, `windows-desktop` | Your adapter's *decision-making* is Rust, but it needs to invoke a real external build tool (Gradle, `rustc`, a compiler) that doesn't speak OmniForge's own protocol. |

## The real steps, today

1. **Write an `adapter.yaml` manifest** declaring `id`, `version`,
   `protocol` (`in-process/v1` or `out-of-process/v1`), and
   `capabilities` (languages, component kinds, targets, operations) —
   validated against [`specs/adapter.schema.json`](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/specs/adapter.schema.json).
   Check it on its own, before registering anything:
   ```sh
   rai adapter validate path/to/your/adapter.yaml
   ```
2. **Implement `validate`/`compile`** — either in Rust (in-process) or
   as a script/binary speaking the wire protocol (out-of-process). For
   an out-of-process adapter, remember the real constraints
   `crates/omni-adapter-api/src/process.rs` enforces on the child
   process: no shell invocation, a controlled environment (only
   `PATH`/`SystemRoot`/`SystemDrive`/`TEMP`/`TMP`/`HOME`/`USERPROFILE`
   are passed through, nothing else from the parent), the project root
   as the working directory, and an enforced timeout.
3. **Optionally declare a `dev` block** (see
   [docs/adapter-protocol.md](../adapter-protocol.md#dev-serve-capability-adapteryamls-optional-dev-block))
   if your target can run as a long-lived dev server. This requires
   your build output to follow the runnable-package convention: exactly
   one file under `app/` and a `run-config.json` at the output root.
4. **Run it through the conformance checker**
   (`omni_adapter_api::conformance::check_manifest_invariants`) — every
   shipped adapter's test suite calls this; yours should too. It checks
   non-empty id/version/targets/operations, only known operation/kind
   names, and a known protocol tag.
5. **Register it in `crates/omni-cli/src/registry.rs`.** Today, this is
   the explicit, reviewed list of adapters compiled into the `rai`
   binary — there is no third-party or dynamic adapter loading yet (see
   [docs/security-model.md](../security-model.md)'s adapter trust
   model). Adding your adapter means adding Rust code to this
   repository and recompiling, not dropping a plugin into an existing
   installation.

## What this tutorial does not claim

There is currently no separate "Adapter SDK" crate beyond
`omni-adapter-api` itself, and no `rai adapter create` scaffolding
command — writing a new adapter today means hand-authoring the manifest
and implementation following an existing adapter as a template. This is
a real, tracked gap (see [docs/roadmap.md](../roadmap.md)), not
something this tutorial can make easier than it currently is.

## A worked example to study

`android-gradle` (`crates/omni-android-adapter`) is a complete, real
example of the "in-process, shells out to a real tool" style — see
[28. Understanding the Android development workflow](28-the-android-development-workflow.md)
and [ADR 0011](../decisions/0011-android-gradle-adapter.md). `node-backend`
(`adapters/node-backend/adapter.js`) is a complete example of the
out-of-process style reusing `ProcessAdapter` with zero changes to
`omni-adapter-api`'s public surface — see
[25. Node.js and JavaScript integration](25-nodejs-and-javascript-integration.md)
and [ADR 0012](../decisions/0012-node-backend-adapter.md).

## Common errors

- **`rai adapter validate` rejects your manifest** — check it against
  `specs/adapter.schema.json` directly; the schema error will name the
  exact field.
- **Conformance check fails on an unknown operation/kind name** — only
  the operation/kind vocabulary `omni-core` already knows is accepted;
  you cannot invent a new component kind without a core change.
- **Your out-of-process adapter's child process can't find an
  environment variable it expects** — the controlled environment
  allowlist is deliberately minimal; if your adapter genuinely needs
  something else passed through, that's a change to
  `process::controlled_env`/`controlled_env_with`, not something you
  can work around from the adapter side.

## Related tutorials

- [38. Writing tests for an adapter or feature](38-writing-tests-for-an-adapter-or-feature.md)
- [docs/ADDING_AN_ADAPTER.md](../ADDING_AN_ADAPTER.md) — the deeper developer-guide version of this tutorial.
- [12. Language and platform adapters](12-language-and-platform-adapters.md)
