# Build pipeline guide

The real sequence behind `rai build <target>`, `rai check`, and
`rai build all`, with a worked trace. For the cache-key algorithm in
full detail, see [caching.md](caching.md); for parallel target
scheduling, see [build-system.md](build-system.md) (this guide
summarizes both in the context of the full pipeline, rather than
duplicating either).

## The pipeline, step by step

Implemented in `crates/omni-cli/src/orchestrator.rs::build_target` —
one call builds (or validates) *one* target. `rai build all` calls it
once per enabled target.

1. **Look up the target** in `omni.yaml`. Not present → `Skipped`,
   `E-BUILD-UNKNOWN-TARGET`. Present but `enabled: false` → `Skipped`,
   an info-level `I-BUILD-TARGET-DISABLED` (not a failure).
2. **Check adapter configuration.** Enabled but no `adapter` set →
   `Failed`, `E-BUILD-MISSING-ADAPTER-CONFIG` (`rai check`/project
   loading should already have caught this; the orchestrator re-checks
   rather than trusting the caller).
3. **Check adapter availability.** Configured adapter not present in
   this CLI build's registry → `Unsupported`,
   `E-BUILD-ADAPTER-UNAVAILABLE`. This is what keeps `rai build all`
   honest: an enabled target with no real adapter is reported as
   unsupported, never silently skipped and never counted as success.
4. **Resolve components.** Compute the target's root components and
   resolve them (dependency graph, cycle detection, capability checks —
   see [ARCHITECTURE_DEEP_DIVE.md §7](ARCHITECTURE_DEEP_DIVE.md#7-component-resolution-and-dependency-graphs)).
   Any resolution error → `Failed` with the resolver's diagnostics.
5. **Resolve paths.** The target's `entry` path (if configured) is
   resolved safely against the project root; the per-target output
   directory `<build.output>/<target>` is resolved/created as an
   `OutputDir` (canonicalized, verified inside the project root).
6. **Validate-only mode** (`rai check`): call `adapter.validate(ctx)`
   and stop — no cache lookup, no files written beyond the (empty)
   output directory `OutputDir::resolve` creates.
7. **Compile mode** (`rai build`): compute the cache key (see
   [caching.md](caching.md)). On a hit, restore the cached tree and
   report `Success`/`cache: hit`. On a miss, call
   `adapter.compile(ctx)`.
8. **Artifact verification.** Every artifact the adapter reports is
   re-read from disk (size + SHA-256, via `fsutil::sha256_file`). Any
   claimed artifact that can't be re-read fails the whole target —
   `E-BUILD-ARTIFACT-VERIFY`. A successful-looking adapter result is
   never enough on its own.
9. **Cache store.** On success with caching enabled, the output tree
   is stored under the computed key for next time.

## `rai build <target>` vs. `rai build all`

- `rai build web` builds exactly one target; any non-`Success` status
  is exit code 1.
- `rai build all` builds every target with `enabled: true`. If any
  target is `Failed`, the whole command fails (exit 1) regardless of
  flags. If one or more enabled targets are `Unsupported` and
  `--allow-partial` was **not** passed, the command also fails (exit
  1) — partial success is never the default. With `--allow-partial`,
  the command exits 0, prints `build PARTIAL`, and the build report's
  overall `status` field reflects `partial` (never `success`).

## The build report

Schema: `specs/build-report.schema.json` (`omniforge.dev/build-report/v1`).
Written by `commands/build.rs` after every `rai build` invocation, to
`dist/build-report.json`. Fields: project name/version, an RFC 3339
timestamp, overall `status` (`success`/`failed`/`partial`, *derived*
from the per-target statuses — never set independently, so it cannot
drift from what actually happened), and one `TargetReport` per target:
adapter id/version, status
(`success`/`failed`/`partial`/`unsupported`/`skipped`), cache result
(`hit`/`miss`/`disabled`), the verified artifact list (path, byte
count, SHA-256), and every diagnostic produced. No secrets,
environment variables, or absolute-outside-project paths are ever
written into it.

## Parallel target builds

`build_target` runs everything for *one* target sequentially (its own
component graph, in dependency order — intra-target parallelism is
Planned, not implemented). *Across* multiple targets, `omni.yaml`'s
`build.parallel` field chooses the scheduling:

- **`false` (default).** Targets build one after another.
- **`true`**, with more than one target to build: each target builds
  on its own OS thread (`std::thread::scope` in
  `crates/omni-cli/src/commands/build.rs`), joined, then results are
  assembled into `build-report.json` in the *original* target-name
  order — never completion order — so the report stays deterministic
  regardless of which adapter finished first. This is safe because
  independent targets cannot collide on disk: the cache is scoped per
  target (`.omniforge/cache/<target>/...`) and output is scoped per
  target (`dist/<target>/...`). Proven for both the sequential and
  parallel path by `crates/omni-cli/tests/build_all_partial_failure.rs`
  and `crates/omni-cli/tests/parallel_build.rs`, including failure
  isolation under concurrency.

## A worked trace: `rai build backend` on `examples/hello-backend` (first run, cold cache)

1. `backend` is enabled in `omni.yaml`, `adapter: python-backend` →
   step 2/3 pass.
2. The resolver finds `svc.greeter` implements `backend` via
   `python-backend`, checks `python-backend`'s manifest declares the
   `backend` target, the `service` kind, and the `compile` operation —
   all true → step 4 passes with one resolved component.
3. `backend/service.json` (the target's `entry`) resolves inside the
   project root; `dist/backend/` is created as an `OutputDir`.
4. Cache key computed over: target name + adapter id/version, the
   entry file's bytes, (no `contract` configured for this example),
   `svc.greeter`'s `component.yaml` bytes and its `service.py` bytes
   (name-sorted — only one component here), every file under
   `public/` (none in this example). First run → miss.
5. `ProcessAdapter::compile` spawns a real Python interpreter, sends
   the wire-protocol request, and gets back a response claiming
   `app/service.py`, `run-config.json`, `output.txt`, `run.sh`,
   `run.bat`, `build-manifest.json` as artifacts.
6. Every one of those paths is re-read from `dist/backend/` and hashed
   — if `output.txt` genuinely contains the script's real captured
   stdout, verification passes.
7. The output tree is stored under the computed cache key.
8. A second `rai build backend` with no changes recomputes the exact
   same key, finds the stored tree, and reports `cache: hit` without
   re-invoking Python at all.

## See also

- [caching.md](caching.md) — the cache-key algorithm's exact
  byte-ordering and what it deliberately does *not* track
  (per-file dependency granularity).
- [build-system.md](build-system.md) — the same pipeline from the
  "what's implemented vs. still sequential" angle.
- [ARCHITECTURE_DEEP_DIVE.md](ARCHITECTURE_DEEP_DIVE.md) — where this
  pipeline sits relative to the resolver, the adapter trait, and
  diagnostics.
- [troubleshooting.md](troubleshooting.md) — every `E-BUILD-*` code's
  exact meaning and fix.
