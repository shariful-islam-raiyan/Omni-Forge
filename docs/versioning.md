# Versioning, compatibility, and upgrading

This page is the policy: what each version number means, what triggers
a bump, and how the framework/project/schema/adapter version concepts
relate to each other. Three companion documents go deeper on specific
parts of this without duplicating it:

- [COMPATIBILITY.md](COMPATIBILITY.md) — a single at-a-glance matrix of
  every version axis this project has (framework, CLI, project schema,
  adapter protocol, per-adapter, generated-project) and which ones can
  currently drift independently of each other.
- [MIGRATIONS.md](MIGRATIONS.md) — the policy for *introducing* a
  breaking schema change in the future (none has happened yet), and the
  documented contract a real migration engine would need to satisfy —
  explicitly labeled as a future design, not existing code.
- [RELEASE_PROCESS.md](RELEASE_PROCESS.md) / [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) —
  the lifecycle for cutting an actual OmniForge release (distinct from
  a project's own version, see below).

[upgrading.md](upgrading.md) remains the short, practical "I just want
to upgrade" checklist — read that first if you're not trying to
understand the underlying policy.

## Semantic versioning

OmniForge follows `MAJOR.MINOR.PATCH`:

- **MAJOR** — a breaking change: an existing, valid `omni.yaml` stops
  building, a documented CLI command's behavior changes incompatibly, or
  a schema's existing fields change meaning. None have happened yet
  (the project has not reached `1.0.0`).
- **MINOR** — a real, additive feature that does not break an existing
  project: a new optional manifest field, a new adapter, a new CLI
  subcommand, a new schema version that an old document still validates
  against unchanged. The CLI rename (`omni` → `rai`, with `omni` kept as
  a working deprecated alias), the real `rai test` system, and the
  `project.framework`/`project.metadata` manifest fields all land as
  MINOR bumps — nothing about them breaks a project that predates them.
- **PATCH** — a bug fix with no interface change: the symlink/junction
  path-escape fix, a dependency CVE pin, a corrected error message.

OmniForge is pre-`1.0.0`. Per semver's own convention, a `0.x` version
*may* include breaking changes in a minor bump, but this project's own
practice (see `CONTRIBUTING.md`) is to avoid that where realistically
possible and call it out loudly in `CHANGELOG.md` when it can't be
avoided — `0.x` is used here as "not yet claiming production-grade
stability," not as an excuse for careless breakage.

## What triggers each kind of change, concretely

| Change | Version bump |
|---|---|
| New adapter (new language/platform support) | MINOR |
| New optional manifest field (schema stays backward compatible) | MINOR |
| New CLI subcommand or flag | MINOR |
| Bug fix, security fix, dependency pin | PATCH |
| A schema's `additionalProperties: false` object gains a *required* new field | MAJOR (this project avoids this — new fields are added as optional with sensible defaults specifically to not force this) |
| A CLI command's documented behavior changes incompatibly, or is removed | MAJOR |
| The project manifest schema version itself changes (`omniforge.dev/project/v2`) | MAJOR, and the old version keeps validating under its own schema until explicitly retired |

## Framework version vs. project version

`omni.yaml`'s own `project.version` (e.g. `0.1.0`) is **your project's**
version — it has no relationship to which OmniForge release built it.
`rai --version` reports the CLI's own version, independent of any
project it operates on.

What a build does *not* do is stamp "built by OmniForge vX.Y.Z"
anywhere in `dist/`'s output artifacts. What a project's own root *does*
record, once, at creation time, is which OmniForge version `rai create`
used: every generated project gets an `omniforge.lock` (machine-readable
JSON) and a `PROJECT_INFO.md` (human-readable) carrying
`framework_version`, a comparable `framework_version_code`
(`MAJOR*1_000_000 + MINOR*1_000 + PATCH`), the `project_schema_version`
it targets, a `created_at` timestamp, and a locally-unique `project_id`
— see [project-structure.md](project-structure.md#omniforgelock-and-project_infomd).
Inspect it later with:

```sh
rai project info      # full provenance + compatibility with the installed rai
rai project version    # just the version fields, for scripting
rai project doctor     # exits non-zero if the project's schema is too new for this rai
rai project upgrade    # back-fills a missing lock for a pre-provenance project
```

A project's lock file is written once and never silently rewritten by
`rai create`; `rai project upgrade` only ever adds a missing one (never
overwrites an existing, compatible one), and refuses to touch a lock
whose `project_schema_version` is newer than this CLI understands rather
than guessing at it.

## Schema compatibility

Every manifest document (`omni.yaml`, `component.yaml`, `adapter.yaml`,
the web app manifest, build/test reports) declares its own
`schema: omniforge.dev/<kind>/vN` field, validated against the matching
JSON Schema embedded in the `rai` binary (`specs/*.schema.json`). A
schema version bump (`v1` → `v2`) is reserved for a genuinely breaking
change to that document kind; additive fields are added to the existing
version instead (see `project.rs`'s `test`/`framework`/`metadata` fields,
all added without a schema version bump). A document declaring an
unknown or mismatched schema version fails validation explicitly
(`E-SCHEMA-PROJECT` and friends) rather than being silently
misinterpreted.

## Adapter compatibility

Each adapter manifest (`adapter.yaml`) declares its own `version` and a
`protocol` (`in-process/v1` or `out-of-process/v1`). The out-of-process
wire protocol itself is versioned (`omniforge.dev/adapter-protocol/v1`,
checked by every request/response round trip — see
`docs/adapter-protocol.md`); a future protocol version would need every
existing out-of-process adapter script to be updated, which is exactly
why the protocol has stayed deliberately small and stable so far.

## Upgrading OmniForge itself

```sh
# cargo install --git / --path, re-run to pick up new commits/tags:
cargo install --git https://github.com/shariful-islam-raiyan/Omni-Forge --branch main omni-cli --force
rai --version   # confirm the new version
```

`--force` is required because `cargo install` refuses to overwrite an
existing binary of the same name otherwise. There is no `rai self-update`
command — see [installation/updates below](#checking-for-and-installing-updates)
for why, and how to check what's new before upgrading.

### Checking for, and installing, updates

- **Check your installed version**: `rai --version`.
- **See what changed**: read `CHANGELOG.md` in this repository before
  upgrading, especially any entry marked as a breaking change.
- **Install the latest `main`**: the `cargo install --force` command
  above.
- **Install a specific version**: once tagged releases exist, pin with
  `--tag vX.Y.Z` instead of `--branch main`; until then, pin with `--rev
  <commit-sha>` for a specific, reproducible commit.
- **Verify the binary**: `cargo install` builds from source against the
  repository's own committed `Cargo.lock`, so you get exactly the locked
  dependency versions `cargo audit` already scanned in CI — there is no
  separate downloaded-binary checksum step today because there is no
  downloaded prebuilt binary yet (see the README's Installation section).
- **No `rai self-update`.** OmniForge does not implement a
  self-updating CLI. Automatically downloading and executing a new
  binary over the network is a real security-sensitive operation (code
  execution with whatever privileges the current binary has), and doing
  it safely needs a verified release/checksum pipeline that does not
  exist yet (no tagged releases, no published checksums). Rather than
  ship an update mechanism that can't yet verify what it's installing,
  this project documents the explicit `cargo install --force` path above
  until a real release pipeline exists to build `self-update` on top of
  safely.
- **Recovering from a failed update**: `cargo install --force` either
  succeeds and replaces the binary, or fails and leaves the previous
  binary untouched — there is no partial/half-upgraded state to recover
  from, since Cargo builds the new binary fully before replacing the old
  one.

## Upgrading an existing project

Because manifest schemas are additive within a version, an existing
project's `omni.yaml` continues to work unchanged against a newer `rai`.
To adopt a new feature:

1. Read the relevant doc (e.g. [testing.md](testing.md) for `rai test`'s
   `test:` block, [project-structure.md](project-structure.md) for
   `framework`/`metadata`).
2. Add the new, optional field(s) to your existing `omni.yaml`.
3. Run `rai check` to confirm the manifest still validates.

No migration script is needed or provided, because nothing about the
additive fields requires rewriting existing content.

## Migrating from `omni` to `rai`

See [migration-omni-to-rai.md](migration-omni-to-rai.md) — a CLI rename,
not a project-format change; no `omni.yaml` edits are needed.
