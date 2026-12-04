# When (and when not) to use OmniForge

[COMPARISON.md](COMPARISON.md) answers "how does OmniForge relate to
tool X." This document answers the more practical question: **given a
real project, should you reach for OmniForge at all, and for how much
of it?** It's organized around concrete scenarios, each backed by a
real example in this repository, not a hypothetical.

The short version: OmniForge is useful when a project genuinely spans
more than one language/platform and you want one project file and one
CLI across them, built on real toolchains with real tests behind every
claim. It adds nothing — and arguably gets in the way — for a
single-language, single-platform project that a direct framework
already serves well. See [BENEFITS.md](BENEFITS.md) for what the
coordination layer concretely buys you, and
[why-omniforge.md](why-omniforge.md) for the problem statement behind
all of this.

## A quick decision guide

```
Is the whole project one language, one platform, one framework
(e.g. a Next.js app, a Flutter app, a single Django service)?
  └─ Yes → Use that framework directly. OmniForge adds an extra layer
            of project description and a CLI for no real benefit when
            there's nothing to coordinate across.

Does the project span two or more genuinely different
languages/platforms (e.g. a static page + a Python API, or an Android
app + a backend), and do you want one project file, one CLI, and a
declared contract between the pieces?
  └─ Yes → OmniForge's coordination layer is built for exactly this.
            Check the "supported today" table below before committing —
            only a specific set of target/language combinations are
            real and tested.

Does the project need a platform OmniForge has no adapter for
(iOS, Linux/macOS desktop, C/C++, Dart/Flutter, a multi-screen Android
UI, a real web framework like React/Next.js)?
  └─ Yes → Build that part directly with its own tooling. OmniForge
            can still coordinate the parts it *does* support alongside
            it (see "Combining" below), but it cannot replace the part
            it has no adapter for.

Is the project already happily using Bazel, Nx, Turborepo, or another
mature monorepo build system across many packages?
  └─ Yes → Don't migrate off a working, mature system for OmniForge.
            OmniForge's niche is a small number of genuinely different
            languages in one project, not large-scale monorepo task
            orchestration.
```

## What's actually supported today (the honest menu)

Before applying the guide above, know what OmniForge can really build.
This is the same information as the README's
[implementation status table](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#current-implementation-status)
and [supported targets table](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#supported-targets-and-languages),
restated as "what you can actually combine":

| Target | Adapter | What you get |
|---|---|---|
| `web` | `web-static` | A static HTML/CSS/JS site from escaped templates — no client-side framework, no routing. |
| `backend` | `python-backend` / `node-backend` / `typescript-backend` / `go-backend` / `rust-backend` / `java-backend` | A real, runnable backend script/binary in one of six languages — not a framework, just "validate, (type-check/compile), run" for one script. |
| `android` | `android-gradle` | A real, debug-signed, one-`Activity`/one-`TextView` APK — not a multi-screen app. |
| `windows` | `windows-desktop` | A real, compiled, running native Windows executable — console output or one modal dialog, not a GUI application with its own window. |
| game (`rai game *`, not a `targets:` entry) | `godot` / `bevy` / `unity` / `unreal` | Project orchestration for a real engine project tree — Bevy is verified end to end; Godot/Unity/Unreal are implemented but blocked on toolchain installation in this environment (see [COMPARISON.md](COMPARISON.md#game-engines-godot-unity-unreal-bevy)). |

Not supported at all, with no adapter: iOS, Linux desktop, macOS
desktop, C/C++, Dart/Flutter, Swift, COBOL, PHP, Ruby. See
[README.md's "Explicitly unsupported / planned"](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#explicitly-unsupported--planned).

## Scenario 1: a static page in front of a small API

**Use OmniForge.** This is the project's own best-tested proof point —
[`examples/hello-fullstack`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/hello-fullstack) builds a
static `web` target and a `python-backend` `backend` target from one
`omni.yaml`, with a declared `api-contract.json` checked against real
HTTP responses, and `rai dev` starts both with one command, auto-picked
ports, and clean Ctrl-C shutdown of the real backend process.

```sh
cd examples/hello-fullstack
rai dev
```

Without OmniForge, this is two terminals, two manually-tracked ports,
and no automated check that the frontend's expected API shape matches
what the backend actually returns. With it, one command, one declared
contract, one shutdown sequence. This is squarely the problem
OmniForge is built for.

**Don't use OmniForge** if the "web" side needs to be a real React/Vue/
Next.js application with client-side state and routing — `web-static`
cannot produce that output. Build the frontend with its own framework
and, if you still want OmniForge coordinating the backend alongside it,
see "Combining," below.

## Scenario 2: a single-language, single-platform app

**Don't use OmniForge.** If the entire project is one Next.js app, one
Flutter app, or one Django service, there is nothing to coordinate
*across* — OmniForge's value is entirely in the coordination layer
above a toolchain, and a single-target project pays the cost of
learning `omni.yaml`/the component model/the adapter concept for zero
benefit over using that framework's own CLI directly. Reach for
OmniForge only once a second genuinely different target enters the
picture.

## Scenario 3: an Android app alongside a backend

**Use OmniForge, with eyes open about the narrow Android scope.**
[`examples/hello-android`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/hello-android) shows the real,
Verified path: `rai build android` genuinely invokes Gradle and
produces a real debug APK. If the actual product need is "one Activity
showing a message from a backend," pairing `android-gradle` with a
`backend` target under one `omni.yaml` is a legitimate use of
OmniForge's coordination.

**Don't use OmniForge as an Android app's primary framework.** The
adapter supports one `Activity`/one `TextView`, no Jetpack Compose UI,
no release signing, no `.aab`, no emulator/device install step (see
[ADR 0011](decisions/0011-android-gradle-adapter.md)). A real,
multi-screen Android app should be built in Android Studio directly;
if that app also needs a companion backend, build the backend with
OmniForge or anything else, and integrate them by hand — OmniForge
doesn't yet have a way to "adopt" an existing, already-complex Android
project into its component model.

## Scenario 4: component reuse across a page (navbar, footer, repeated UI)

**Use OmniForge's component composition** if the project is already on
`web-static`. [`examples/navbar-demo`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/navbar-demo) shows a
`ui.page` component embedding a separately-authored, reusable
`ui.navbar` component's rendered output via `composes` (see
[ADR 0010](decisions/0010-component-composition-via-slots.md));
[`examples/component-contracts-demo`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/component-contracts-demo)
extends this with a component's declared output flowing into a sibling
component's input, and a declared event becoming a real
`data-omni-event` attribute (see
[ADR 0018](decisions/0018-component-outputs-and-events.md)). This is a
genuinely real, tested feature — worth using once a project is already
built on `web-static`.

**Don't expect this to behave like a JS component framework.** There's
no client-side reactivity, no event *handling* (the attribute is
emitted; nothing is wired to JavaScript behavior, since there's no JS
runtime involved) — if interactive UI behavior is the actual goal, this
is the wrong tool; use React/Vue/Svelte directly.

## Scenario 5: a Rust game with a companion web presence

**Use OmniForge** if the game is built with Bevy — it's a normal Cargo
crate, so `rai game build windows`/`rai game validate`/`rai game test`
work today with zero new installs, verified end to end against a real
compiled, launched `.exe`
([`examples/bevy-2d-platformer`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/bevy-2d-platformer),
[`examples/bevy-3d-thirdperson`](https://github.com/shariful-islam-raiyan/Omni-Forge/tree/main/examples/bevy-3d-thirdperson)). If
the same project also wants a static landing page, `rai build all`
builds both under one `omni.yaml` with one CLI.

**Don't expect the same from Godot/Unity/Unreal today**, not because
the adapters are fake, but because the real engine binaries aren't
installed on this project's own development machine — every
build-affecting operation for those three honestly reports `BLOCKED`
rather than a fake success (see
[COMPARISON.md](COMPARISON.md#game-engines-godot-unity-unreal-bevy)).
If your own machine *does* have Godot/Unity/Unreal installed, the
adapters' structural validation and (for Godot) toolchain-discovery
code already works — but verify with `rai game doctor`/`rai game
engines` before relying on the build/export path for anything real.

## Scenario 6: a large, established monorepo (many packages, one ecosystem)

**Don't migrate to OmniForge.** If a project already uses Bazel, Nx, or
Turborepo successfully across dozens of packages in one or two
language ecosystems, that tooling is more mature on exactly the axes
that matter at that scale — remote caching/execution, fine-grained
incremental builds, a large rule/plugin ecosystem (see
[COMPARISON.md](COMPARISON.md#build-and-package-tools-cargo-npm-gradle-cmake-bazel)).
OmniForge's local, per-project cache and single-OS-thread parallel
target builds are not built for, or tested at, that scale.

## Scenario 7: you need iOS, Linux desktop, macOS desktop, or a C/C++ component

**Don't use OmniForge for that target — there is no adapter.** This
isn't a soft limitation; these genuinely need an environment (macOS/
Xcode for iOS, the actual target OS for Linux/macOS desktop builds, a
C/C++ compiler) that doesn't exist on OmniForge's own development
machine, so none of the three was attempted, faked, or stubbed. `rai`
will fail honestly (`E-BUILD-ADAPTER-UNAVAILABLE`) rather than silently
produce nothing. Build that target with its native toolchain; if the
rest of the project uses OmniForge-supported targets, they can still
coordinate alongside it manually (two separate build steps in CI, for
example) until (if ever) an adapter for that platform exists.

## Combining OmniForge with a direct framework

The realistic middle ground, today:

1. **Build the framework-specific part with its own tooling** (a React/
   Next.js frontend, a Django service, an iOS app) — don't force it
   through an adapter that doesn't exist or doesn't fit.
2. **Let OmniForge coordinate the parts it genuinely supports**
   (`web-static` for a static companion page, a backend script, Android,
   Windows, or a Bevy game) under one `omni.yaml`.
3. **Treat the two as separate build steps in CI/scripts** where they
   meet — e.g. `npm run build` for the Next.js app, `rai build all` for
   the OmniForge-managed targets, both invoked from the same pipeline.
   There is no mechanism today for OmniForge to *orchestrate* an
   external framework's own build (no "shell out to `next build` as a
   target" adapter exists) — only to sit alongside it.

This is an honest, deliberately unglamorous answer: OmniForge is not
trying to absorb every framework's build step into its own CLI today.
Its real, tested value is coordinating a small number of genuinely
different languages/platforms that already have OmniForge adapters,
not displacing tools that already do their own job well.
