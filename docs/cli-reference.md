# CLI reference: `rai`

This is the detailed reference for every `rai` subcommand. For a shorter
table and a guided first walkthrough, see the README's
[CLI command reference](../README.md#cli-command-reference) and
[getting-started.md](getting-started.md). For the `omni` → `rai` rename,
see [migration-omni-to-rai.md](migration-omni-to-rai.md).

Every command returns a non-zero exit code on failure and prints
structured, stable-coded diagnostics (`E-...`) to stderr — see
[troubleshooting.md](troubleshooting.md) for the full table of codes.

## `rai --version`

Prints the installed CLI version and exits 0.

## `rai --help` / `rai <command> --help`

Prints usage for the whole CLI, or one subcommand.

## `rai create <name> [--author <name>]`

Scaffolds a new project in a new directory named `<name>` (must be
lowercase letters/digits/hyphens, starting with a letter; refuses to
touch an existing non-empty directory). Writes:

- `omni.yaml` — project manifest, with a `framework:` block crediting
  OmniForge and a `metadata:` block for your own project's
  author/description/license (see [project-structure.md](project-structure.md)).
- `omniforge.lock` / `PROJECT_INFO.md` — machine- and human-readable
  version provenance: the exact OmniForge version and version code that
  created this project (see
  [project-structure.md](project-structure.md#omniforgelock-and-project_infomd)
  and the [`rai project`](#rai-project-infoversiondoctorupgrade) commands
  below).
- `web/app.yaml`, `lib/components/ui.home/`, `public/style.css` — a
  working `web` target and its one component.
- `README.md` — a project-specific walkthrough.
- `LICENSE` — MIT by default; replace freely.

`--author` sets *this project's* author — `omni.yaml`'s
`metadata.author`, and the `project_author` field in `omniforge.lock`/
`PROJECT_INFO.md`. It has no effect on OmniForge's own framework-creator
attribution (`project.framework.creator`), which always credits Shariful
Islam Raiyan regardless of this flag.

Today's template only scaffolds a `web` target. Exit 1 on an invalid name
or a non-empty target directory.

## `rai check [--target <name>] [--json]`

Validates `omni.yaml`, discovers and validates every component, and
resolves each enabled (or the one named) target's adapter — without
writing any build output. For a target whose adapter needs a real
toolchain probe (e.g. `python-backend`), this really invokes it in
validate mode. Exit 1 if any target fails validation.

## `rai adapter list [--json]`

Lists every adapter compiled into this binary: its protocol
(`in-process/v1` or `out-of-process/v1`), declared capabilities
(languages, component kinds, targets, operations), and external tool
requirements.

## `rai adapter validate <path> [--json]`

Validates a third-party or in-progress adapter manifest on its own
(schema validation + conformance checks) — accepts a directory
containing `adapter.yaml` or a direct path to one. Does **not** register,
load, or execute the adapter. Useful while developing a new adapter.

## `rai doctor`

Checks the local Rust toolchain and every built-in adapter's declared
external tool requirements, actually invoking each one (trying every
known alias — e.g. `python3`/`python`/`py`) rather than assuming from
`PATH` alone.

## `rai build <target|all> [--allow-partial]`

Builds one target, or every enabled target with `all`. Writes
`dist/<target>/...` and `dist/build-report.json` (schema
`omniforge.dev/build-report/v1`). Fails (exit 1) if any enabled target
has no available adapter, unless `--allow-partial` is passed (in which
case the build report records that target as `unsupported` and the
command still exits non-zero only if a target that *does* have an
adapter actually fails).

## `rai dev [targets...] [--port NAME=PORT]`

Builds and serves every enabled target (or just the ones named) at once.
A `web`-like target gets a built-in static file server; a target whose
adapter declares dev-serve support gets a real, supervised, long-lived
child process with graceful-then-hard-kill shutdown on Ctrl-C. Ports
auto-pick a free ephemeral port unless pinned via `omni.yaml`'s
`targets.<name>.dev.port` or `--port NAME=PORT`. See
[dev-workflow.md](dev-workflow.md).

## `rai test [targets...] [--json] [--timeout-secs <n>]`

Runs a real test command for each enabled target (or just the ones
named). See [testing.md](testing.md#rai-test-real-per-target-test-execution)
for the full decision order (explicit `test:` config → documented
convention → honest `notestsfound`), the report schema
(`dist/test-report.json`, schema `omniforge.dev/test-report/v1`), and
every supported convention. `--timeout-secs` overrides every target's
configured or default timeout for this invocation. Exit 1 if any target
fails, times out, or errors; exit 0 if every target passes or if nothing
had a test to run.

## `rai package <target|all>`

Archives an already-built target's `dist/<target>/` into a single
`dist/<target>.zip`. Requires `rai build <target>` to have run first —
packaging and building are deliberately separate steps. Generic across
every adapter; needs no adapter-specific knowledge since it only walks
an already-trusted output directory.

## `rai clean`

Removes the project's build output directory, after verifying it
resolves strictly inside the project root (never deletes the project
root itself, even if `build.output` is misconfigured to point at it).

## `rai seo check <target> [--json]`

Real, heuristic technical-SEO checks against an already-built target's
`index.html`: non-empty title, meta description, viewport, canonical
link, exactly one `<h1>`, every `<img>` apparently has `alt=`, not marked
`noindex`. Exits non-zero if any check fails — usable as a CI gate. See
[seo.md](seo.md).

## `rai seo report <target> [--json]`

The same checks as `seo check`, but always exits 0 — informational only,
for a dashboard or a non-blocking CI step.

## `rai project info|version|doctor|upgrade`

Inspects or maintains a project's `omniforge.lock` version provenance.
Distinct from the top-level `rai doctor` above, which checks the
*environment* (Rust toolchain, adapter requirements) — `rai project
doctor` checks one specific project's recorded provenance instead. See
[versioning.md](versioning.md#framework-version-vs-project-version) and
[project-structure.md](project-structure.md#omniforgelock-and-project_infomd).

- **`rai project info [--json]`** — prints the full picture: this
  project's name/author/id/creation time, which OmniForge version (and
  version code) created it, the version installed now, its
  `project_schema_version`, and whether the two are compatible. Exits 0
  even when no `omniforge.lock` exists (reports that plainly) or when
  it's incompatible (reports that in the output; `doctor` below is the
  one that signals failure via exit code).
- **`rai project version [--json]`** — just the version fields (the
  installed CLI's version, and the version recorded in the lock file, if
  any), for scripting.
- **`rai project doctor`** — exits non-zero only when an `omniforge.lock`
  exists and its `project_schema_version` is *newer* than this CLI
  supports (a real incompatibility); a missing lock file (a legacy
  project) is reported but does not fail the check.
- **`rai project upgrade`** — back-fills a missing `omniforge.lock` for a
  project that predates version-provenance tracking, stamped with
  *today's* date (never a fabricated original creation time — the output
  says so explicitly) and the author already recorded in `omni.yaml`'s
  `metadata.author`, if any. A no-op if a compatible lock file already
  exists (never silently overwrites it); exits 1 without writing
  anything if the existing lock's schema is newer than this CLI
  understands.
