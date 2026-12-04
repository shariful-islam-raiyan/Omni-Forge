# 14 — Understanding the build pipeline

## Purpose and expected outcome

Trace exactly what happens, step by step, when you run `rai build
<target>`, including how caching, artifact verification, and parallel
target builds fit in. You'll be able to predict the exit code and
`build-report.json` contents for a given scenario.

## Prerequisites

- [09 — Understanding the OmniForge architecture](09-omniforge-architecture.md)
- [13 — Adapter capabilities](13-adapter-capabilities.md)

## The orchestrator, one target at a time

`crates/omni-cli/src/orchestrator.rs::build_target` is the whole
orchestrator. One call builds one target; `rai build all` calls it
once per enabled target. The steps, in order (see
[docs/build-system.md](../build-system.md) for the authoritative
version):

1. Look up the target in `omni.yaml`. Not present → `Skipped`,
   `E-BUILD-UNKNOWN-TARGET`. Present but `enabled: false` → `Skipped`
   with an informational `I-BUILD-TARGET-DISABLED` (not a failure).
2. Enabled but no `adapter:` configured → `Failed`,
   `E-BUILD-MISSING-ADAPTER-CONFIG`.
3. Configured adapter not compiled into this CLI build → `Unsupported`,
   `E-BUILD-ADAPTER-UNAVAILABLE`. This is the path that keeps
   `rai build all` honest: an enabled target with no real adapter is
   reported as unsupported, never silently skipped and never counted
   as a success.
4. Compute and resolve the target's component graph (see
   [11 — Component discovery, dependencies, and composition](11-component-discovery-dependencies-composition.md)).
5. Resolve the target's `entry` path (if any) and output directory
   safely against the project root.
6. **Validate-only mode** (`rai check`): call `adapter.validate(ctx)`
   and stop — no cache lookup, no files written.
7. **Compile mode** (`rai build`): compute the cache key (see
   [15 — Build caching and reproducible builds](15-build-caching-and-reproducible-builds.md));
   on a hit, restore the cached tree; on a miss, call
   `adapter.compile(ctx)`.
8. **Artifact verification**: every artifact the adapter *claims* to
   have written is re-read from disk (size + SHA-256). If any claimed
   artifact can't be re-read, the whole target fails with
   `E-BUILD-ARTIFACT-VERIFY` — a successful-looking adapter result is
   never trusted on its own.
9. On success with caching enabled, the output tree is stored under
   the computed key for next time.

## `rai build <target>` vs. `rai build all`

- `rai build web` builds exactly one target; any non-`Success` status
  exits 1.
- `rai build all` builds every `enabled: true` target. Any `Failed`
  target fails the whole command (exit 1), regardless of flags. If
  one or more targets are `Unsupported` and `--allow-partial` was
  **not** passed, the command also fails — partial success is never
  the silent default.

```sh
rai build all --allow-partial
```

With `--allow-partial`, the command exits 0 and prints `build
PARTIAL`; the written `build-report.json`'s overall `status` field
reflects `partial`, never `success`.

## The build report

Every `rai build` writes `dist/build-report.json` (schema
`omniforge.dev/build-report/v1`): project name/version, a timestamp,
an overall `status` (`success`/`failed`/`partial`, derived from the
per-target statuses — never set independently, so it can't drift from
what actually happened), and one `TargetReport` per target with its
adapter id/version, status, cache result (`hit`/`miss`/`disabled`),
the verified artifact list (path, byte count, SHA-256), and every
diagnostic produced.

## Parallel target builds

By default (`build.parallel: false` in `omni.yaml`), `rai build all`
builds targets one after another. Setting `build.parallel: true` runs
each target on its own OS thread (`std::thread::scope`) when there's
more than one target to build — safe because the cache and output
directories are scoped per target, and each target's component graph
is resolved independently. Results are still assembled into
`build-report.json` in the original target-name order, never
completion order, so the report stays deterministic.

**Support-status note**: this parallelizes *across* targets only. One
target's own component graph still builds sequentially even under
`build.parallel: true` — that remains Planned (see `docs/roadmap.md`).

## Try it

```sh
cd examples/hello-fullstack
rai build all
cat dist/build-report.json
```

Run it a second time with no changes — the report's `cache` field for
each target should read `hit`.

## Common errors

| Code | Cause |
|---|---|
| `E-BUILD-UNKNOWN-TARGET` | The target name isn't recognized in `omni.yaml`. |
| `E-BUILD-MISSING-ADAPTER-CONFIG` | An enabled target has no `adapter:` set. |
| `E-BUILD-ADAPTER-UNAVAILABLE` | The named adapter isn't compiled into this CLI build. |
| `E-BUILD-ARTIFACT-VERIFY` | The adapter claimed an artifact exists, but it couldn't be re-read from disk afterward. |

## Related tutorials and references

- [15 — Build caching and reproducible builds](15-build-caching-and-reproducible-builds.md)
- [16 — Project validation and diagnostics](16-project-validation-and-diagnostics.md)
- [docs/build-system.md](../build-system.md) — the full reference
- [docs/resolver.md](../resolver.md)
