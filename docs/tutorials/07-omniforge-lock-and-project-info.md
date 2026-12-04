# 07. Understanding `omniforge.lock` and `PROJECT_INFO.md`

## Purpose and expected outcome

Understand what version-provenance information `rai create` records
about your project, why it exists, and how to inspect or repair it
later with `rai project *`.

## Prerequisites

- [04. Creating your first project](04-creating-your-first-project.md)

## What gets written, and when

Every project `rai create` generates gets two files, written **once**,
at creation time, and never silently rewritten afterward:

- **`omniforge.lock`** — machine-readable JSON.
- **`PROJECT_INFO.md`** — a human-readable rendering of the same
  fields, provided for convenience. You can edit or delete it freely;
  nothing reads it back.

Example `omniforge.lock`:

```json
{
  "schema": "omniforge.dev/project-lock/v1",
  "framework": "OmniForge",
  "cli": "rai",
  "framework_version": "0.2.0",
  "framework_version_code": 2000,
  "project_schema_version": 1,
  "created_at": "2026-12-03T16:44:47.040341300+00:00",
  "project_id": "f284e0bde75943dd",
  "project_name": "my-app",
  "project_author": "Jane Dev"
}
```

- `framework_version_code` is `MAJOR*1_000_000 + MINOR*1_000 + PATCH` —
  a single comparable integer answering "is this project's recorded
  version older or newer than the `rai` running now."
- `project_id` is a **locally-unique identifier, not a security
  token** — don't treat it as a secret or an auth credential.
- `project_author` is set by `rai create --author <name>` — distinct
  from OmniForge's own `project.framework.creator` in `omni.yaml`,
  which always credits Shariful Islam Raiyan.

## Why this exists

"Which version of our own tooling built this project" is a real
question once a framework has had more than one release. Before this
feature existed, there was no way to answer it except guessing from a
project's age. See
[docs/versioning.md](../versioning.md#framework-version-vs-project-version)
for the full versioning model this fits into.

## Inspecting it: `rai project *`

```sh
rai project info
```

Prints the full picture: this project's name/author/id/creation time,
which OmniForge version (and version code) created it, the version
installed now, its `project_schema_version`, and whether the two are
compatible. Exits 0 even when no `omniforge.lock` exists (it reports
that plainly) or when it's incompatible (reported in the output —
`doctor`, below, is the one that signals failure via exit code).

```sh
rai project version
```

Just the version fields, for scripting.

```sh
rai project doctor
```

Exits non-zero **only** when an `omniforge.lock` exists and its
`project_schema_version` is *newer* than the installed `rai`
understands — a genuine incompatibility. A merely-missing lock file (a
legacy project) is reported but does not fail the check.

```sh
rai project upgrade
```

Back-fills a missing `omniforge.lock` for a project that predates
version-provenance tracking. Stamped with **today's date** — it never
fabricates an original creation time it doesn't actually know. A safe
no-op if a compatible lock already exists (it never overwrites one);
exits 1 without writing anything if the existing lock's schema is
newer than this CLI understands.

See [docs/cli-reference.md](../cli-reference.md#rai-project-infoversiondoctorupgrade)
for every flag and exact exit-code semantics.

## Common errors

- `rai project doctor` exits 1: your installed `rai` is older than the
  one that created this project's lock file. Upgrade `rai`.
- `rai project info` reports "no lock file found": this project
  predates version provenance, or the file was deleted. Run `rai
  project upgrade` to back-fill one.

## Where to go next

- [08. Building and running your first project](08-building-and-running-your-first-project.md)
- [docs/versioning.md](../versioning.md)
- [MIGRATIONS.md](../MIGRATIONS.md) if you're wondering what happens
  across a schema version bump.

## Support status

**Verified.** 17 tests across `omni-core` (version-code derivation,
`ProjectLock` construction/round-trip/compatibility, schema
validation, loader read/write round-trips, corrupt-JSON/unknown-schema
rejection) and `omni-cli` (the full
create→info/version/doctor/upgrade flow, `--author` propagation, the
legacy-no-lock path, a forced future-schema-version failure) back this
feature, plus a manual smoke test against the real `rai.exe` binary.
