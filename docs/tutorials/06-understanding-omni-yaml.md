# 06. Understanding `omni.yaml`

## Purpose and expected outcome

Understand every section of `omni.yaml` — the one file that describes
an OmniForge project — well enough to confidently edit one by hand.

## Prerequisites

- [05. Generated project structure](05-generated-project-structure.md)

## The full shape

This is the schema (`specs/project.schema.json`, `schema:
omniforge.dev/project/v1`), showing every field with its default where
one exists — see [docs/project-format.md](../project-format.md) for the
authoritative reference this tutorial summarizes:

```yaml
schema: omniforge.dev/project/v1

project:
  name: hello-web          # ^[a-z][a-z0-9-]{1,63}$
  version: 0.1.0           # semver-ish: \d+\.\d+\.\d+(-pre)?

  framework:               # optional; rai create's default template fills this in
    name: OmniForge
    creator: Shariful Islam Raiyan
    repository: https://github.com/shariful-islam-raiyan/Omni-Forge

  metadata:                # optional; THIS project's own info, distinct from framework above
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
      port: 4280           # optional; omit to auto-pick a free port
  android: { enabled: false }
  ios: { enabled: false }
  windows: { enabled: false }
  linux: { enabled: false }
  macos: { enabled: false }
  backend:
    enabled: false
    contract: backend/api-contract.json   # optional; validated as part of the build

components:
  directory: lib/components     # default shown

build:
  output: dist                  # default shown
  cache: true                   # default shown
  parallel: false                # default shown; true builds independent targets concurrently

security:
  strict_adapter_permissions: true   # default shown
  audit_dependencies: true           # default shown; not yet actively enforced by rai itself

test:
  targets:
    backend:
      command: ["pytest", "tests/"]  # required; run exactly as written, no shell
      cwd: backend                   # optional; defaults to the project root
      timeout_secs: 60               # optional; default 300

game:                              # optional; see docs/game-development/overview.md
  entry: game/game.yaml
```

Every top-level section except `schema`, `project`, and `targets` is
optional and defaults as shown above.

## `project.framework` vs. `project.metadata`

These two blocks are easy to conflate, and deliberately kept separate:

- **`project.framework`** credits the *framework* — OmniForge itself,
  and its creator, Shariful Islam Raiyan. The default template
  populates it. Nothing in `rai` reads or enforces it; it's pure
  attribution, the same way a tool-generated `package.json` might
  mention the tool that generated it.
- **`project.metadata`** is **your** project's own information —
  author, email, license, description. This is the block you're
  expected to fill in; `author`/`email` start blank on purpose.
  `rai create --author "Jane Dev"` sets `metadata.author` for you at
  creation time.

## `targets`

Each key is a known target name
(`web`/`android`/`ios`/`windows`/`linux`/`macos`/`backend`) — an
unknown key is a hard error (`E-PROJECT-UNKNOWN-TARGET`), never
silently ignored. A target with `enabled: true` must name an
`adapter:`, or `E-PROJECT-MISSING-ADAPTER` fires. Not every valid
target name has a real adapter today — see
[12. Language and platform adapters](12-language-and-platform-adapters.md)
for exactly which ones do.

## `components.directory`

Where `rai` looks for `component.yaml` files, recursively. See
[10. Components and component specifications](10-components-and-component-specifications.md).

## `build`

- `output` — where build artifacts land (`dist/` by default).
- `cache` — enables the local, content-addressed build cache (see
  [15. Build caching and reproducible builds](15-build-caching-and-reproducible-builds.md)).
- `parallel` — when `true`, independent targets build concurrently,
  one OS thread each, in `rai build all`/`rai dev`.

## `security`

- `strict_adapter_permissions` — see
  [docs/security-model.md](../security-model.md).
- `audit_dependencies` — stored and schema-validated, but **not yet
  actively read by `rai` itself** to conditionally run anything (CI
  does run real `cargo audit` separately — see
  [docs/roadmap.md](../roadmap.md)'s Security section). Don't assume
  setting this field changes `rai`'s own runtime behavior today.

## `test`

Per-target explicit test commands — see
[docs/testing.md](../testing.md) and
[16. Project validation and diagnostics](16-project-validation-and-diagnostics.md).

## `game` (optional)

Points `rai game *` commands at a separate, core-validated
`game.yaml` (schema `omniforge.dev/game-project/v1`). This is
deliberately **not** a `targets.<name>.entry` — a real Godot/Unreal
project is a whole engine-owned tree, not an OmniForge component. See
[32. Game development architecture](32-game-development-architecture.md).

## Validation, concretely

1. **Schema validation** catches structural problems (unknown keys,
   wrong types, malformed `name`/`version`).
2. **Schema version check** — `schema:` must equal exactly
   `omniforge.dev/project/v1`; anything else is
   `E-PROJECT-SCHEMA-VERSION`. Only one version exists today.
3. **Semantic validation** — `E-PROJECT-UNKNOWN-TARGET`,
   `E-PROJECT-MISSING-ADAPTER`, `E-PROJECT-NAME` (see
   [docs/troubleshooting.md](../troubleshooting.md)).

All three categories are reported together by `rai check`, so you see
every problem in one pass instead of stopping at the first.

## Path safety

`components.directory`, `build.output`, and a target's `entry` are all
resolved with a path-safety primitive that rejects absolute paths and
any `..` that would escape the project root. See
[docs/security-model.md](../security-model.md).

## Common errors

| Code | Cause |
|---|---|
| `E-SCHEMA-PROJECT` | `omni.yaml` failed JSON Schema validation — the message includes the failing JSON pointer. |
| `E-PROJECT-SCHEMA-VERSION` | `schema:` isn't `omniforge.dev/project/v1`. |
| `E-PROJECT-UNKNOWN-TARGET` | A key under `targets:` isn't a recognized target name. |
| `E-PROJECT-MISSING-ADAPTER` | A target has `enabled: true` but no `adapter:`. |

## Where to go next

- [07. omniforge.lock and PROJECT_INFO.md](07-omniforge-lock-and-project-info.md)
- [10. Components and component specifications](10-components-and-component-specifications.md)
- [docs/project-format.md](../project-format.md) for the full,
  authoritative reference.

## Support status

**Verified.** The schema shown is read directly from
`specs/project.schema.json`/`docs/project-format.md`, which this
project's own `omni-core` loader enforces with real passing tests.
