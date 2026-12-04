# 31. Platform-specific project configuration

## Purpose and expected outcome

Understand how `omni.yaml`'s `targets:` block configures each platform
differently, and what's shared versus adapter-specific.

## Prerequisites

- [06. Understanding omni.yaml](06-understanding-omni-yaml.md)

## The shared shape

Every target entry under `targets:` in `omni.yaml` shares the same
basic shape (schema `omniforge.dev/project/v1`, see
[docs/project-format.md](../project-format.md)):

```yaml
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
```

The known target names are exactly `web, android, ios, windows, linux,
macos, backend` (`KNOWN_TARGETS`) — anything else is a hard
`E-PROJECT-UNKNOWN-TARGET` error, never silently ignored. A target with
`enabled: true` and no `adapter` key is `E-PROJECT-MISSING-ADAPTER`.

## What's common to every target

- **`enabled`** — whether `rai build all`/`rai check`/`rai dev` touch
  this target at all.
- **`adapter`** — which adapter builds it. Today: `web-static` (web),
  `python-backend`/`node-backend`/`typescript-backend`/`go-backend`/
  `rust-backend`/`java-backend` (backend), `android-gradle` (android),
  `windows-desktop` (windows).
- **`entry`** — an adapter-specific entry file, resolved with
  `omni_core::paths::safe_join` (rejects absolute paths and any `..`
  escaping the project root — see [docs/security-model.md](../security-model.md)).
- **`dev.port`** — optional; omit to auto-pick a free ephemeral port
  (see [20. Building and serving a web project](20-building-and-serving-a-web-project.md)
  and [docs/dev-workflow.md](../dev-workflow.md)).

## What's adapter-specific

| Target | Entry file schema | What it configures |
|---|---|---|
| `web` | `omniforge.dev/webapp/v1` | Page title, root component, SEO block (see [21. SEO support](21-seo-support.md)) |
| `backend` | adapter-owned, not core-validated (`omniforge.dev/backend-app/v1` plain JSON) | Root component, entry script |
| `backend.contract` | `omniforge.dev/api-contract/v1` | The declared HTTP API shape, schema-validated and cache-key-relevant at build time (see [22. Full-stack project and API contract](22-full-stack-project-and-api-contract.md)) |
| `android` | `omniforge.dev/android-app/v1` | Package name, app label, `min_sdk`/`target_sdk`/`compile_sdk`, root component (see [28. Understanding the Android development workflow](28-the-android-development-workflow.md)) |
| `windows` | `omniforge.dev/windows-app/v1` | App name, root component (see [30. Desktop targets and current support](30-desktop-targets-and-current-support.md)) |

A target's `contract` is checked at **build time**, not project-load
time: an invalid contract fails that specific target's build with an
`E-API-CONTRACT-*` diagnostic rather than failing `rai check` for the
whole project up front.

## Common errors

- **`E-PROJECT-UNKNOWN-TARGET`** — a typo'd or unsupported target name
  (e.g. `ios` is a known *name* but has no adapter yet — enabling it
  fails with `E-BUILD-ADAPTER-UNAVAILABLE` at build time, not at load
  time).
- **`E-PROJECT-MISSING-ADAPTER`** — `enabled: true` with no `adapter:`
  key.
- A build-time path error from `entry` — check the path is relative and
  stays inside the project root.

## Related tutorials

- [06. Understanding omni.yaml](06-understanding-omni-yaml.md)
- [16. Project validation and diagnostics](16-project-validation-and-diagnostics.md)
- [13. Adapter capabilities](13-adapter-capabilities.md)
