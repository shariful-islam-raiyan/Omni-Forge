# Project format: `omni.yaml`

Schema: `specs/project.schema.json` (`schema: omniforge.dev/project/v1`).
Loader: `crates/omni-core/src/loader.rs`.

## Shape

```yaml
schema: omniforge.dev/project/v1

project:
  name: hello-web          # ^[a-z][a-z0-9-]{1,63}$
  version: 0.1.0           # semver-ish: \d+\.\d+\.\d+(-pre)?

  framework:               # optional; `rai create`'s default template fills this in
    name: OmniForge
    creator: Shariful Islam Raiyan
    repository: https://github.com/shariful-islam-raiyan/Omni-Forge

  metadata:                # optional; this project's own info, distinct from `framework` above
    description: A new application built with OmniForge
    author: ""
    email: ""
    license: MIT

targets:
  web:
    enabled: true
    adapter: web-static    # required when enabled: true
    entry: web/app.yaml    # adapter-specific; optional, resolved safely against project root
    dev:
      port: 4280           # optional; omit to auto-pick a free port (see dev-workflow.md)
  android: { enabled: false }
  ios: { enabled: false }
  windows: { enabled: false }
  linux: { enabled: false }
  macos: { enabled: false }
  backend:
    enabled: false
    contract: backend/api-contract.json   # optional; validated as part of the build, see api-contract-format.md

components:
  directory: lib/components     # default shown

build:
  output: dist                  # default shown
  cache: true                   # default shown
  parallel: false                # default shown; true builds independent targets concurrently (see build-system.md#parallel-target-builds) -- only affects building more than one target at once, not within one target

security:
  strict_adapter_permissions: true   # default shown; see security-model.md
  audit_dependencies: true           # default shown; not yet actively enforced (see roadmap)

test:
  targets:
    backend:
      command: ["pytest", "tests/"]  # required; run exactly as written, no shell
      cwd: backend                   # optional; defaults to the project root
      timeout_secs: 60               # optional; default 300

game:                              # optional; see "Game projects" below
  entry: game/game.yaml
```

## Game projects (`game:`, optional)

`game.entry` points `rai game *` commands (`init`, `validate`,
`engines`, `doctor`, `dev`, `build`, `export`, `test` — see
[docs/game-development/overview.md](game-development/overview.md)) at a
game-project entry file (`omniforge.dev/game-project/v1`, schema
`specs/game-project.schema.json`), resolved safely with the same
`safe_join` every other entry path in this project uses.

This is **deliberately not** a `targets.<name>.entry` the way
`android/app.yaml`/`web/app.yaml` are: a real Godot or Unreal project
describes a whole engine-owned project tree (scenes, scripts, a
`.uproject`), not an OmniForge *component* `rai build android` would
resolve against. Routing it through the same `targets:`/component-
resolver machinery would mean inventing a fake component just to
satisfy a model that doesn't fit. `game.entry` is a new, additive,
optional top-level field instead — a project with no `game:` block
validates exactly as it did before this field existed, and a project
using `rai game *` does not need any `targets:` entry enabled at all
(see `examples/open-world-android/omni.yaml`, whose only `targets:`
entry is a disabled placeholder required only because `targets:` must
be non-empty).

Unlike `android/app.yaml` (core-validated) and `backend/service.json`
(adapter-owned, not core-validated), `game.yaml` is core-validated —
the same precedent `android-app.schema.json` set — because the mission
this feature was built for explicitly requires configuration to be
validated before any engine build starts, with actionable errors. See
[docs/game-development/overview.md](game-development/overview.md) and
[ADR 0020](decisions/0020-game-engine-selection.md) for the full
design rationale.

`project.framework` and `project.metadata` are both entirely optional and
read by nothing in the loader, resolver, or any adapter — they exist only
so a project carries visible attribution (which framework it was built
with, and separately, this project's own author/description/license).
`framework` is filled in by `rai create`'s default template crediting
OmniForge and its creator; `metadata` is the block meant for *you* to
edit. See `docs/project-structure.md` and the generated project's own
`README.md` for the full explanation. Neither block is required —
omitting either keeps a project valid.

Every top-level section except `schema`, `project`, and `targets` is
optional and defaults as shown above (`crates/omni-core/src/spec/project.rs`).
Per-target `contract` and `dev` are themselves optional additions to the
*same* `omniforge.dev/project/v1` schema (added in the "Unified Application
Runtime" milestone) — additive and fully backward compatible, so no schema
version bump was needed: an `omni.yaml` written before they existed still
validates unchanged, and omitting either on a given target keeps its old
behavior (no build-time contract check; `rai dev` auto-picks a free port).

## Validation

1. **Schema validation** (`specs/project.schema.json`) catches structural
   problems: unknown top-level keys, wrong types, malformed name/version.
2. **Schema version check** — `schema` must equal exactly
   `omniforge.dev/project/v1`; anything else is `E-PROJECT-SCHEMA-VERSION`.
   There is currently one supported version. The compatibility policy:
   a `v2` would be handled by adding a new `SchemaKind`/parser path and
   accepting both for a deprecation window, documented here when it
   happens — nothing speculative is implemented today.
3. **Semantic validation** (`semantic_checks` in `loader.rs`):
   - `E-PROJECT-UNKNOWN-TARGET` — a target key is not one of
     `KNOWN_TARGETS` (`web, android, ios, windows, linux, macos, backend`).
     Unknown targets are a hard error, not silently ignored, per rule 15 of
     the engineering brief: an unsupported target must never look like an
     accepted one.
   - `E-PROJECT-MISSING-ADAPTER` — a target has `enabled: true` but no
     `adapter` key.
   - `E-PROJECT-NAME` — empty project name (schema already enforces the
     pattern; this guards the case schema validation is bypassed by a
     direct `ProjectFile` construction, e.g. in tests).

All three categories are returned together as `OmniError::Invalid(Vec<Diagnostic>)`
so `rai check` can print every problem in one pass instead of stopping at
the first.

A target's `contract` is **not** checked here — it's a build-time
dependency, not a project-load-time one: `crates/omni-cli/src/orchestrator.rs::build_target`
resolves and schema-validates it (and feeds its bytes into that target's
build cache key) as part of `rai build`/`rai check`'s per-target
resolution pass, so an invalid contract fails that target's build with an
`E-API-CONTRACT-*`/`E-SCHEMA-API-CONTRACT` diagnostic rather than being
silently accepted at load time and only discovered later. See
[api-contract-format.md](api-contract-format.md).

## Path resolution

`components.directory` and `build.output` (and a target's `entry`) are
resolved with `omni_core::paths::safe_join`, which rejects absolute paths
and any `..` that would escape the project root — see
[security-model.md](security-model.md).

## Compatibility policy

- A project file's `schema` must match a version this CLI build knows
  about exactly; there is no fuzzy "best effort" parsing of an unknown
  version.
- Only one version (`v1`) exists today, so there is nothing to migrate
  from yet. When `v2` is introduced, this document will state which
  fields changed and whether `v1` projects keep working unmodified.
