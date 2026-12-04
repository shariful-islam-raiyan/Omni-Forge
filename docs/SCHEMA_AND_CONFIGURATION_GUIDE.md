# Schema and configuration guide

Every document OmniForge reads or writes is a versioned JSON Schema
(draft-07) under `specs/*.json`, with an explicit `"$id"` and a
`"schema"` property pinned to a `const` string tag (e.g.
`"omniforge.dev/project/v1"`) that the real document must declare
exactly — an unrecognized or missing tag is rejected, never silently
coerced. This document is a **navigational index**: what each schema
is for, its tag, and where the detailed field-by-field reference
already lives. It does not re-explain every field — that would
duplicate the documents linked below.

`specs/*.json` currently contains exactly eleven schema files:

| File | Schema tag | Consumed by | Detailed reference |
|---|---|---|---|
| `project.schema.json` | `omniforge.dev/project/v1` | `omni-core::loader`, every command | [project-format.md](project-format.md) |
| `component.schema.json` | `omniforge.dev/component/v1` | `omni-core::components` | [component-specification.md](component-specification.md) |
| `adapter.schema.json` | `omniforge.dev/adapter/v1` | `omni-core::schema`, `rai adapter validate`, the conformance checker | [ADAPTER_API_REFERENCE.md](ADAPTER_API_REFERENCE.md) |
| `webapp.schema.json` | `omniforge.dev/webapp/v1` | `web-static` only, referenced from `targets.web.entry` | [project-format.md](project-format.md) |
| `android-app.schema.json` | `omniforge.dev/android-app/v1` | `android-gradle` only, referenced from `targets.android.entry` | [decisions/0011-android-gradle-adapter.md](decisions/0011-android-gradle-adapter.md) |
| `windows-app.schema.json` | `omniforge.dev/windows-app/v1` | `windows-desktop` only, referenced from `targets.windows.entry` | [decisions/0016-windows-desktop-adapter.md](decisions/0016-windows-desktop-adapter.md) |
| `build-report.schema.json` | `omniforge.dev/build-report/v1` | written by `rai build` to `dist/build-report.json` | [BUILD_PIPELINE_GUIDE.md](BUILD_PIPELINE_GUIDE.md) |
| `test-report.schema.json` | `omniforge.dev/test-report/v1` | written by `rai test` to `dist/test-report.json` | [testing.md](testing.md) |
| `api-contract.schema.json` | `omniforge.dev/api-contract/v1` | validated when a target declares `contract:` | [api-contract-format.md](api-contract-format.md) |
| `game-project.schema.json` | `omniforge.dev/game-project/v1` | `rai game *`, any `GameEngineAdapter`, referenced from `omni.yaml`'s `game.entry` | [game-development/overview.md](game-development/overview.md) |
| `project-lock.schema.json` | `omniforge.dev/project-lock/v1` | `rai create`/`rai project *`, written to `omniforge.lock` | [versioning.md](versioning.md#framework-version-vs-project-version), [project-structure.md](project-structure.md#omniforgelock-and-project_infomd) |

One real exception, by design, not oversight: the `python-backend`/
`node-backend`/etc. entry file (`backend/service.json` in a typical
project) has its own convention
(`omniforge.dev/backend-app/v1`, plain JSON) but **no corresponding
`specs/*.json` file** — it is deliberately *not* core-validated, only
adapter-validated. [component-specification.md](component-specification.md)
explains exactly why: unlike `webapp.schema.json`/`android-app.schema.json`
(core-validated, like every target-entry format above), the backend
entry format is owned entirely by the adapter that reads it, so adding
a seventh backend-language adapter never requires a core schema change.

## How to read any one schema file

Every file follows the same shape:

```jsonc
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "https://omniforge.dev/<kind>/v1.schema.json",
  "title": "OmniForge <Kind> v1",
  "type": "object",
  "required": [ /* ... */ ],
  "additionalProperties": false,
  "properties": { /* ... */ }
}
```

`additionalProperties: false` is used throughout — an unknown field in
a real document is a validation error, not silently ignored. This is
enforced consistently, so a typo'd field name fails loudly at `rai
check`/`rai build` time rather than being quietly dropped.

## Versioning a schema

A `vN` → `vN+1` bump is reserved for a **breaking** change to that
document kind (e.g. the adapter schema's `protocol` enum migration from
`jsonrpc/v1` to `out-of-process/v1`, done once, before any
out-of-process adapter existed to depend on the old name — see
[ADR 0005](decisions/0005-out-of-process-python-backend.md)). An
additive, backward-compatible field is added to the *existing* version
instead — `project.schema.json` has gained `test`/`framework`/
`metadata`/`game` fields over time without ever bumping past `v1`. See
[versioning.md](versioning.md#schema-compatibility) for the full
policy and [MIGRATIONS.md](MIGRATIONS.md) for what changing a schema
version in practice would require.

## Where configuration actually lives, end to end

- **`omni.yaml`** (project root) — the one file every command starts
  from. See [project-format.md](project-format.md) and
  [tutorials/06-understanding-omni-yaml.md](tutorials/06-understanding-omni-yaml.md).
- **`component.yaml`** (one per component directory under
  `components.directory`, default `lib/components/<name>/`) — see
  [component-specification.md](component-specification.md).
- **A target's `entry` file** (`web/app.yaml`, `backend/service.json`,
  `android/app.yaml`, `windows/app.yaml`, or `game/game.yaml`) — format
  depends entirely on which adapter/engine owns that target.
- **`adapter.yaml`** (one per adapter, embedded into the `rai` binary
  at compile time for every adapter this repository ships) — see
  [ADAPTER_API_REFERENCE.md](ADAPTER_API_REFERENCE.md).
- **`omniforge.lock`** (project root, written once by `rai create`) —
  version provenance, not day-to-day configuration. See
  [versioning.md](versioning.md).

## See also

- [project-format.md](project-format.md) — `omni.yaml` field by field.
- [component-specification.md](component-specification.md) —
  `component.yaml` field by field, plus the backend entry-file
  convention.
- [ADAPTER_API_REFERENCE.md](ADAPTER_API_REFERENCE.md) — `adapter.yaml`
  field by field.
- [api-contract-format.md](api-contract-format.md) — `api-contract.json`
  field by field.
- [MIGRATIONS.md](MIGRATIONS.md) — what changing any of the above would
  actually require.
