# Why OmniForge?

This document explains what problem OmniForge is trying to solve, how it
relates to tools that already exist, and — honestly — where those tools
remain more mature today. It is not a claim that OmniForge is better than
everything listed here; most of these tools solve a different problem
than OmniForge does, and several solve it far more completely within
their own scope.

For a broader, table-driven comparison covering many more tools (Next.js,
React, Vue, Angular, Svelte, Kotlin Multiplatform, native Android/iOS,
Qt, .NET MAUI, Express, NestJS, Django, FastAPI, Spring Boot, Godot,
Unity, Unreal, Bevy, Cargo, npm, Gradle, CMake, Bazel), see
[COMPARISON.md](COMPARISON.md). For a scenario-based "should I actually
use this" guide, see [WHEN_TO_USE_OMNIFORGE.md](WHEN_TO_USE_OMNIFORGE.md).
For what using OmniForge concretely buys you versus costs, see
[BENEFITS.md](BENEFITS.md).

## The problem

A project with a web frontend, a backend service, and a mobile app
normally needs three separate build systems, three separate sets of
conventions, and manual glue to make the pieces agree on how they talk to
each other. Each piece's own ecosystem (`npm`, `pip`, Gradle, …) is
excellent at building *that* piece, but nothing coordinates across them
as one project without either picking a single language for everything,
or hand-rolling a meta-build layer per project.

OmniForge's bet: a project can describe itself once (`omni.yaml`), as a
set of reusable **components** and a set of **targets**, and a small,
versioned **adapter protocol** lets each target be built by its *real*
toolchain (a real `rustc`, a real Python interpreter, a real Gradle) —
coordinated by one language-neutral core and one CLI (`rai`) — without
forcing every piece into the same language or runtime.

## Where OmniForge fits relative to existing tools

These tools solve related but genuinely different problems. Lumping them
together as direct competitors would be misleading, so this table
separates what each is actually *for*:

| Tool | What it actually is | How it relates to OmniForge |
|---|---|---|
| **Flutter** | A UI toolkit + runtime: write once in Dart, render with Flutter's own engine on many platforms (including a real custom rendering pipeline, not a thin wrapper). | Solves cross-platform *UI rendering* with one language and one engine. OmniForge does not have a UI rendering engine at all — `web-static` emits plain HTML, there's no cross-platform widget system. A future `dart-flutter` adapter under OmniForge could let a component *declare* a Flutter implementation the same way it declares a web one today, but OmniForge itself is never going to be a Flutter alternative for rendering. |
| **React Native** | A UI framework: write in JavaScript/TypeScript, render through native platform widgets via a bridge. | Same category as Flutter — a single-language cross-platform UI framework. OmniForge's component model is deliberately *not* a UI framework; it's a contract (inputs/outputs/events) that different platform-specific implementations fulfill independently, not a shared rendering runtime. |
| **Electron / Tauri** | Package a web frontend (Electron: with a bundled Chromium + Node; Tauri: against the OS's native webview) as a desktop application. | Solves "ship a web UI as a desktop app." OmniForge's `windows-desktop` adapter today compiles and runs a native Rust executable directly — architecturally closer to a native build than to wrapping a webview. There's no reason a future OmniForge adapter couldn't target Tauri or Electron as a `windows`/`linux`/`macos` implementation choice, but that doesn't exist yet. |
| **Bazel** | A hermetic, highly scalable, multi-language build system with a declarative dependency graph (`BUILD` files) and remote caching/execution, used at very large scale (Google-originated). | The closest real relative on the *build-orchestration* side. Bazel is far more mature: remote execution, fine-grained incremental builds down to individual files, a huge rule ecosystem. OmniForge's dependency graph and content-addressed local cache (`docs/caching.md`) are a much smaller-scale version of the same idea — no remote execution, no sandboxed hermetic builds, a dependency graph scoped to one project's components rather than a monorepo-wide target graph. OmniForge's differentiator isn't scale; it's that a target's *implementation choice* (which language/adapter builds it) is itself part of the declared contract, not just a build rule. |
| **Nx / Turborepo** | Monorepo task orchestration and caching for JavaScript/TypeScript-centric workspaces (and, for Nx, a plugin ecosystem reaching into other languages). | Closer in spirit than Bazel for "one repo, multiple apps, shared caching" — but both are fundamentally JS/TS-ecosystem-first tools with plugins extending outward, whereas OmniForge's core has no privileged language at all; Python, Node, Go, and Rust backends all go through the exact same generic out-of-process adapter mechanism with zero special-casing in the core. |
| **Traditional per-language build systems** (`cargo`, `go build`, `npm`/`pip`, Gradle) | Each is the authoritative, mature way to build *that* language's own code, and OmniForge does not try to replace any of them — it shells out to the real tool in every case (`cargo test`/`go test`/`pytest`/`npm test` for `rai test`; real `rustc`/`go build`/`tsc`/Gradle for builds). | OmniForge's value, if any, is strictly in the coordination layer above these — never in reimplementing what they already do well. |

## What OmniForge can do today

Verified, tested, real — not aspirational:

- One project manifest (`omni.yaml`) coordinating multiple independent
  targets (`web`, `backend`, `android`, `windows` today).
- Five real backend language adapters (Python, Node.js, TypeScript, Go,
  Rust) sharing one generic out-of-process protocol with zero
  language-specific code in the core engine.
- A real Android build (genuine Gradle invocation, a real signed debug
  APK) and a real compiled-and-executed native Windows binary.
- A component model with typed inputs, outputs, composition (`composes`),
  and a validated event-attribute contract — real dependency resolution
  and cycle detection, not just schema acceptance.
- A real build cache (content-addressed, per-target) and real parallel
  scheduling across independent targets.
- `rai test`: real per-target test execution via explicit config or a
  documented, adapter-specific convention (`cargo test`, `go test`,
  `npm test`, `pytest`/`unittest`) — see [testing.md](testing.md).
- A real, reviewed security model for the adapters that exist today — no
  shell invocation anywhere, a controlled subprocess environment, an
  enforced timeout, path-traversal and symlink-escape protection. See
  [security-model.md](security-model.md).

## What OmniForge is designed to do

Architecturally supported, partially built, honestly incomplete:

- **Platform-aware component resolution**: a logical component (e.g. a
  `ui.button`) declaring different implementations per target, with the
  core resolving the right one — this exists for `web`/`backend`/
  `android`/`windows` today, but there is deliberately no claim that
  HTML, native Android views, and a Win32 surface are "the same UI" —
  each implementation is independently authored, not auto-translated.
- **A documented adapter protocol any language can implement**: true in
  principle (any process that speaks the JSON wire protocol qualifies),
  but there is currently no mechanism to load a *third-party* adapter —
  every adapter that runs today is reviewed, repository-shipped code
  (see `docs/security-model.md`'s adapter trust model).
- **Unified backend/frontend coordination over a declared contract**:
  real today for one web+backend pairing (`examples/hello-fullstack`),
  not yet generalized into a routing/service-mesh story for many
  services.

## What OmniForge plans to support (and does not yet)

Honestly not built, not claimed otherwise:

- C, C++, Java, improved Kotlin/Android UI, Dart/Flutter, COBOL, PHP,
  Ruby adapters — none exist yet (see `docs/roadmap.md`).
- iOS, Linux desktop, macOS desktop platforms — no adapter for any of
  them; each genuinely needs a build/verification environment this
  project's own development machine does not have.
- A third-party adapter trust/distribution mechanism, and the sandboxing
  that would need to come with it.
- Prebuilt CLI binaries / GitHub Releases (today: build from source via
  Cargo — see [installation instructions](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#installation)).
- A Win32 GUI surface for `windows-desktop` (today: console only).

## Who should actually use OmniForge today

Realistically: someone building a genuinely multi-language project (e.g.
a static site + a Python or Node service, or an Android app alongside a
backend) who wants one project file and one CLI across both, is
comfortable with each piece being built by its real toolchain rather than
a unified rendering runtime, and does not need iOS/Linux/macOS/C/C++/Java
support yet. If you need a mature, single-language cross-platform UI
framework today, Flutter or React Native are more appropriate. If you
need a battle-tested, massive-scale monorepo build system, Bazel is more
appropriate. OmniForge's niche is coordinating a small number of
genuinely different languages/platforms in one project with real,
verified adapters — not yet broad multi-language/multi-platform coverage,
and not a UI rendering runtime at all.
