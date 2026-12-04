# 08. Building and running your first project

## Purpose and expected outcome

Validate, build, and serve a real OmniForge project end to end, and
understand what each step actually produces on disk.

## Prerequisites

- A project created per
  [04. Creating your first project](04-creating-your-first-project.md)
  (this tutorial uses the repository's own
  [`examples/hello-web`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/hello-web) as a ready-made
  walkthrough — structurally identical to what `rai create` scaffolds).

## Step 1: validate without building

```sh
cd examples/hello-web
rai check
```

Validates `omni.yaml`, discovers and validates every component, and
resolves the enabled target's adapter — without writing any build
output. Exit 1 if any target fails validation; for a target whose
adapter needs a real toolchain probe (not the case for `web-static`,
which runs in-process), this really invokes it in validate mode.

## Step 2: build

```sh
rai build web
```

Expected result: writes `dist/web/` — a real static site (HTML
rendered from escaped templates, copied CSS/JS/assets, a build
manifest) — and `dist/build-report.json` (schema
`omniforge.dev/build-report/v1`). Exit 1 if the target has no
available adapter (not the case here).

## Step 3: serve it

```sh
rai dev web
```

Builds (reusing the cache if nothing changed) and serves the target.
You'll see a line like:

```
READY web http://127.0.0.1:<port>
```

Open that URL: a real page with an `<h1>` from `web/app.yaml`'s
configured input, a message from the component's default input, and
`public/style.css` applied. Press Ctrl-C to stop.

Running `rai dev` with no target names serves **every enabled
target** at once — useful once you have more than one (see
[22. Full-stack project and API contract](22-full-stack-project-and-api-contract.md)).
Ports auto-pick a free one unless pinned via `omni.yaml`'s
`targets.<name>.dev.port` or `--port NAME=PORT`.

## Step 4: clean up

```sh
rai clean
```

Removes the project's build output directory (`dist/` by default),
after verifying it resolves strictly inside the project root — it will
never delete the project root itself, even if `build.output` is
misconfigured to point at it. The build cache under `.omniforge/` is
**not** touched by `clean` — see
[15. Build caching and reproducible builds](15-build-caching-and-reproducible-builds.md).

## What you just exercised

- `rai check` → validation only, no output.
- `rai build <target>` → real output in `dist/`.
- `rai dev [targets...]` → build + serve + managed lifecycle.
- `rai clean` → safe removal of build output only.

All four go through the same orchestration machinery regardless of
which adapter builds the target — see
[14. The build pipeline](14-the-build-pipeline.md) for what's actually
happening underneath each of these commands.

## Common errors

- **`E-PROJECT-NOT-FOUND`**: no `omni.yaml` in the current directory or
  any parent — make sure you `cd` into the project first.
- **`E-WEB-MISSING-INPUT`** / **`E-WEB-ASSET-MISSING`** /
  **`E-WEB-TEMPLATE-RENDER`**: a problem in `web/app.yaml` or the
  component template — see
  [05. Generated project structure](05-generated-project-structure.md#common-errors).
- **`E-DEV-PORT-CONFLICT`**: two targets configured with the exact same
  explicit port — give each its own, or unset one so it auto-picks.

See [docs/troubleshooting.md](../troubleshooting.md) for the complete
table.

## Where to go next

- [09. OmniForge architecture](09-omniforge-architecture.md) to
  understand what just happened underneath.
- [17. Creating a static web project](17-creating-a-static-web-project.md)
  to build your own page from scratch instead of using the generated
  starter.

## Support status

**Verified.** This exact four-step sequence (`check` → `build` → `dev`
→ `clean`) is the project's own primary smoke test, run against the
real compiled `rai` binary, not a mock.
