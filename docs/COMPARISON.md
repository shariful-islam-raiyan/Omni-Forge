# Comparing OmniForge to existing tools

This document is the systematic companion to [why-omniforge.md](why-omniforge.md):
that document explains the problem OmniForge is trying to solve and
walks through a handful of close relatives in prose; this one is a
reference table covering the full, broader list of tools people
reasonably ask about, organized by category, so it can be scanned
rather than read end to end. If a tool below is also covered in
`why-omniforge.md`, this document doesn't repeat that write-up — it
links to it.

**The one claim this document does not make**: that OmniForge is a
better version of any tool listed here, or a universal replacement for
it. Every tool below solves a real problem that OmniForge does not
solve and, in most cases, has no intention of ever solving. OmniForge
is a build/project **orchestrator**: it loads one project manifest,
resolves which adapter builds which part, and calls out to the real
tool — the frameworks, compilers, and engines below keep doing the
actual work they already do. Where OmniForge has an opinion, it's about
*coordinating across* these tools in one multi-language project, not
about replacing any one of them inside its own domain.

For what's actually implemented versus planned (so the comparisons
below don't read as more capable than the real code is), see the
[README's implementation status table](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#current-implementation-status),
[docs/roadmap.md](roadmap.md), and `OMNIFORGE_REPOSITORY_AUDIT.md` at
the repository root. The status words used throughout this document —
**Implemented**, **Verified**, **Partial**, **Planned**, **Blocked**,
**Unavailable** — mean exactly what they mean there:

| Status | Meaning |
|---|---|
| **Implemented** | Real code backs it, with a passing automated test. |
| **Verified** | Implemented, *and* a real external toolchain actually ran and produced a real artifact this session/history (not just a mocked test). |
| **Partial** | The mechanism exists and is exercised, but the behavior it implies isn't fully realized (e.g. an engine adapter that only validates project structure, not a real build). |
| **Planned** | Designed or discussed in the repository's own docs; no code yet. |
| **Blocked** | Code exists and is tested up to the point where it needs a real external toolchain this development machine doesn't have; it reports that honestly rather than faking success. |
| **Unavailable** | Not supported and not currently planned. |

## What OmniForge actually is, in one paragraph

A Rust workspace (`omni-core` + `omni-cli`, binary `rai`) that loads a
project manifest (`omni.yaml`), discovers typed **components**,
resolves which **adapter** builds which named **target** (`web`,
`backend`, `android`, `windows` today), and calls that adapter — which
in turn calls a *real* toolchain (a real `rustc`, `python3`, `node`,
`go`, `javac`, Gradle, or a game engine's CLI). The core never parses
JavaScript, Python, Dart, C++, or GDScript; every line of
language-specific work happens inside an adapter. See
[docs/architecture.md](architecture.md) for the full layering and
[README.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/README.md#what-omniforge-is) for the project-level
summary.

## Web / app frontend frameworks: Next.js, React, Vue, Angular, Svelte

| Tool | What it actually is | Relationship to OmniForge |
|---|---|---|
| **React** | A UI library: components, a virtual DOM, hooks, a huge ecosystem (routing, state management, meta-frameworks built on top). | OmniForge's only web output, the `web-static` adapter, has no virtual DOM, no component lifecycle, no client-side router, and no JSX — it renders a deliberately tiny, non-Turing-complete `{{field}}` substitution template into plain HTML/CSS/JS (see [ADR 0003](decisions/0003-template-only-rendering.md)). OmniForge's "component" (`component.yaml`) is a build-time contract (typed inputs, outputs, composable slots), not a runtime UI component — it shares the word, not the concept. There is no code path by which OmniForge renders or hydrates React. |
| **Next.js** | A full-stack React meta-framework: SSR/SSG, file-based routing, API routes, a build pipeline, a hosting-oriented deployment story (Vercel and others). | No equivalent anywhere in OmniForge. There is no SSR, no routing framework, no API-route convention. A project that genuinely needs a React/Next.js frontend should build it with Next.js directly — OmniForge is not a substitute and does not try to be. (It is conceivable that a future adapter could *invoke* `next build` as part of a multi-target project the same way `android-gradle` invokes Gradle, but that adapter does not exist today — see [Where combining the two makes sense](#where-combining-makes-sense).) |
| **Vue** | A UI framework similar in spirit to React (reactive data binding, single-file components, its own ecosystem). | Same relationship as React: OmniForge's template renderer is not a Vue alternative and has no reactivity system. |
| **Angular** | A full, opinionated application framework (TypeScript-first, dependency injection, RxJS-based reactivity, its own CLI/build tooling). | Angular already *is* a project-orchestration layer for its own ecosystem (components, modules, routing, build config) — the overlap with OmniForge's *coordination* role is real but Angular's scope stays inside "build one TypeScript app," while OmniForge's scope is "coordinate several differently-languaged targets in one project." They're not substitutes for each other. |
| **Svelte / SvelteKit** | A compiler-based UI framework with no virtual DOM, plus a meta-framework (SvelteKit) for routing/SSR. | Closest in spirit to OmniForge's template renderer in that both avoid a runtime virtual DOM — but Svelte compiles real, interactive, stateful components; OmniForge's renderer is static substitution with no reactivity, no compiler step beyond string templating. Different tools solving adjacent but distinct problems. |

**Bottom line**: if the project's web surface needs real interactivity,
client-side state, or routing, none of these frameworks are
replaceable by `web-static` today. `web-static` is appropriate for a
genuinely static page (the one `web` target OmniForge ships), not as a
general web framework.

## Cross-platform UI frameworks: Flutter, React Native, Kotlin Multiplatform, .NET MAUI, Qt

| Tool | What it actually is | Relationship to OmniForge |
|---|---|---|
| **Flutter** | A UI toolkit + runtime: Dart source, Flutter's own rendering engine (Skia/Impeller), one codebase targeting Android/iOS/web/desktop with pixel-identical rendering. | Covered in depth in [why-omniforge.md](why-omniforge.md#where-omniforge-fits-relative-to-existing-tools). OmniForge has no rendering engine of any kind and no shared-UI story across platforms — its Android output (`android-gradle`) and its web output (`web-static`) are two independently-authored implementations of the same logical component, not one UI tree rendered twice. If a project's actual goal is "one UI, many platforms, pixel consistency," Flutter is the correct tool and OmniForge is not a substitute. A `dart-flutter` adapter is listed as a real future possibility (a component could *declare* a Flutter implementation the way it declares a web one) but does not exist — **Planned**, not implemented. |
| **React Native** | Write in JS/TS, render through real native platform widgets via a bridge (or JSI in newer versions). | Same category as Flutter: a single-language, single-UI-tree cross-platform framework. **Unavailable** in OmniForge today, and architecturally not the direction the component model is built in — see why-omniforge.md's React Native row for the longer version. |
| **Kotlin Multiplatform (KMP)** | Share non-UI Kotlin code (business logic, networking, data layer) across Android/iOS/desktop, usually paired with native or Compose Multiplatform UI per platform. | Philosophically closer to OmniForge than Flutter/RN: KMP's own pitch is "share the logic, keep native UI per platform," which rhymes with OmniForge's "declare a component once, let each target supply its own implementation." The difference is layer and maturity: KMP shares actual compiled Kotlin logic across platforms inside one language; OmniForge coordinates *independently implemented* targets, typically in *different* languages, with no shared runtime or compiled logic at all. OmniForge has no Kotlin-sharing mechanism — the one place Kotlin appears today is `android-gradle` generating one fixed Activity template, not a general adapter language. |
| **.NET MAUI** | Microsoft's cross-platform UI framework: one C#/.NET codebase targeting Android/iOS/Windows/macOS via native controls. | Same category as Flutter/RN/KMP-with-Compose: a single-language UI framework with its own build tooling (`dotnet build`/`dotnet publish`). No .NET adapter exists in OmniForge, and no UI-sharing mechanism exists for it to plug into even if one did. |
| **Qt** | A mature, native C++ (with Python/QML bindings) cross-platform UI and application framework, used heavily in desktop and embedded contexts, with its own build system (qmake/CMake integration) and widget set. | No relationship today — no C++ adapter exists (see [ADR list](#build-and-package-tools-cargo-npm-gradle-cmake-bazel) below for why C/C++ is **Planned**, not implemented, blocked on no C/C++ compiler being available on this project's own development machine). If a project needs a mature native desktop UI today, Qt (or platform-native APIs) remain the practical choice; OmniForge's own `windows-desktop` adapter is deliberately narrow — a compiled Rust console binary, no GUI window with its own message loop (one exception: a single modal `MessageBoxW` dialog via raw FFI, see [ADR 0019](decisions/0019-windows-gui-via-template-not-a-new-adapter.md)) — nowhere near Qt's widget/layout system. |

## Native platform development: Android (Java/Kotlin + Gradle), iOS (Swift/Xcode)

| Platform | What it actually is | Relationship to OmniForge |
|---|---|---|
| **Native Android** (Android Studio, Gradle, Kotlin/Java, the full Android SDK/AGP toolchain) | The authoritative way to build a real Android app, with every capability (multiple activities, full Jetpack/Compose UI, Play Store publishing, release signing, `.aab` bundles). | OmniForge's `android-gradle` adapter genuinely invokes a real, locally-discovered Gradle (pinned AGP/Kotlin/compileSdk versions) and produces a real, **Verified** debug-signed APK — but it is a *narrow slice*: one `Activity`, one `TextView` rendered from a component's declared message, no emulator/device install step, no release signing, no `.aab` output, and it is not a UI framework (see [ADR 0011](decisions/0011-android-gradle-adapter.md)). A real Android app with more than one screen, Jetpack Compose UI, or a Play Store release needs native Android development directly; OmniForge's value here is "one project file builds the Android target alongside a web/backend target with the same CLI," not "replaces Android Studio for serious app development." |
| **Native iOS** (Xcode, Swift/SwiftUI, the Apple toolchain) | The authoritative way to build a real iOS app. | **Unavailable** in OmniForge — not narrowly, entirely: there is no iOS adapter, and none can exist without a macOS host with Xcode, which this project's (Windows) development machine does not have. `ios` is a recognized target *name* in `omni.yaml` (so a manifest naming it doesn't fail validation for "unknown target"), but enabling it with no adapter correctly fails the build with `E-BUILD-ADAPTER-UNAVAILABLE` rather than pretending to succeed. If a project needs iOS today, it needs Xcode, full stop — OmniForge adds nothing on this platform yet. |

## Desktop app shells: Electron, Tauri

| Tool | What it actually is | Relationship to OmniForge |
|---|---|---|
| **Electron** | Package a web frontend as a desktop app with a bundled Chromium + Node.js runtime. Mature, heavy, universally compatible. | OmniForge's `windows-desktop` adapter does something architecturally different: it compiles and runs a **real native Rust executable** directly via `rustc` (see [ADR 0016](decisions/0016-windows-desktop-adapter.md)) — there's no bundled browser, no Node runtime shipped, and (today) no GUI window with its own message loop, just a console binary or a single modal dialog. It is not an Electron alternative for shipping a rich web-UI desktop app; it's a much smaller, much narrower native-binary target. |
| **Tauri** | Package a web frontend as a desktop app against the OS's native webview (no bundled browser engine) — Rust-backed, much lighter than Electron. | Closer to OmniForge's own implementation language (Rust) than Electron, and a real candidate for a *future* `windows`/`linux`/`macos` adapter variant that wraps a web target in a native webview shell — but that adapter does not exist. Today's `windows-desktop` adapter does not use a webview at all. |

## Backend web frameworks: Express, NestJS, Django, FastAPI, Spring Boot

| Tool | What it actually is | Relationship to OmniForge |
|---|---|---|
| **Express** (Node.js) | A minimal, unopinionated HTTP routing/middleware library — the de facto baseline for Node backends. | OmniForge's `node-backend` adapter runs a real, dependency-free Node.js script (`adapters/node-backend/adapter.js`'s sibling convention) — it does not provide routing, middleware, or any Express-equivalent. A component's backend implementation is free to `require('express')` and write a real Express app as its source file; OmniForge only validates, compiles (for TypeScript, via `typescript-backend`), and runs/packages whatever script is there — it never replaces the HTTP framework inside that script. |
| **NestJS** | A full, opinionated Node.js/TypeScript backend framework (modules, dependency injection, decorators) built on top of Express/Fastify. | Same relationship as Express, one layer up: nothing stops a `typescript-backend` component's source from being a NestJS application; OmniForge's adapter only runs `tsc`/`node` against whatever's there, with zero awareness of NestJS's module system. |
| **Django** | A full-featured, batteries-included Python web framework (ORM, admin, auth, templating) with its own project/app structure and `manage.py` tooling. | OmniForge's `python-backend` adapter runs a real, stdlib-only Python script by convention — it does not know about Django's project layout, `manage.py`, migrations, or ORM. A Django project's own tooling (`manage.py runserver`, `manage.py migrate`) remains the correct way to develop and run it; there is no code path today for `rai` to drive a Django project through its adapter protocol without restructuring it to fit the simple script contract the adapter expects. |
| **FastAPI** | A modern, type-hint-driven Python web framework with automatic OpenAPI document generation and async support. | Notably, FastAPI's own automatic OpenAPI generation and OmniForge's `api-contract.json` sit in genuinely different places: FastAPI generates its contract *from* the code; OmniForge's format is hand-authored and checked *against* real HTTP responses in tests (see [ADR 0008](decisions/0008-api-contract-is-a-custom-format.md) for why OmniForge's contract format is a small custom format, not OpenAPI). Nothing in OmniForge consumes or produces a FastAPI-style OpenAPI document today — the two "contract" ideas are philosophically similar, not interoperable. |
| **Spring Boot** | A mature, full-featured Java backend framework (dependency injection, embedded servers, a vast ecosystem). | OmniForge's closest adapter is `java-backend`, which compiles one `.java` source file with `javac` and runs it directly with `java -cp` — no servlet container, no dependency injection, no Spring annotations understood. A real Spring Boot application's own Maven/Gradle build remains the correct way to build and run it; `java-backend`'s single-file convention does not fit a Spring Boot project's structure without substantial rework, and no such rework has been attempted. |

**Pattern across this whole category**: OmniForge's backend adapters
(`python-backend`, `node-backend`, `typescript-backend`, `go-backend`,
`rust-backend`, `java-backend`) run *a script or compiled binary a
component declares* — they do not understand, replace, or special-case
any backend *framework*. A component's implementation file is free to
import and use any of the frameworks above; the adapter's job stops at
"validate it exists, compile/type-check it if the language needs that,
run it, capture the result honestly." See
[docs/component-specification.md](component-specification.md) and
[docs/adapter-protocol.md](adapter-protocol.md).

## Go, as a language/ecosystem

Go itself (the `go build`/`go test`/`go mod` toolchain) is one of
OmniForge's real, **Verified** (Windows; macOS/Linux unverified)
backend adapters — `go-backend` compiles a component's `.go` source with
a real `go build` into a genuine standalone executable and runs it
directly, no interpreter involved (see
[ADR 0015](decisions/0015-go-backend-adapter.md)). This is not a
comparison in the sense of "OmniForge vs. Go" — Go is one of the real
toolchains OmniForge's adapters call out to, in the same way Python and
Node are. Nothing about using Go inside an OmniForge project changes
how Go itself works; `go.mod`/`go build`/`go test` remain exactly what
they are. The comparison that *does* apply is **Go's own standard-library
HTTP server vs. a backend framework** — orthogonal to OmniForge, which
has no opinion on it either way (same pattern as the framework table
above).

## Game engines: Godot, Unity, Unreal, Bevy

OmniForge does not render a frame, step physics, or play audio — it
orchestrates a real engine's own CLI/toolchain the same way
`android-gradle` orchestrates Gradle, via `crates/omni-game-api`'s
`GameEngineAdapter` contract and the `rai game *` command family (a
deliberately separate CLI surface from `rai build <target>`, since a
real engine project is a whole engine-owned tree, not a set of OmniForge
components — see
[docs/game-development/overview.md](game-development/overview.md)).

| Engine | What it actually is | Status in OmniForge | What OmniForge adds on top |
|---|---|---|---|
| **Godot** | A free (MIT-licensed), open-source, general-purpose engine with real headless CLI automation (`--headless --export-*`/`--check-only`/`--import`), a mature 2D pipeline and a real, if less automatic, 3D pipeline, no built-in large-open-world streaming subsystem (developers hand-roll chunk loading), and a genuine `CharacterBody3D`/`VehicleBody3D` physics API. See [ADR 0020](decisions/0020-game-engine-selection.md) for a from-evidence writeup. | **Implemented**; engine-invocation **Blocked** in this environment (Godot is not installed on this development machine — structural validation and artifact-inspection code are real and tested; the real export path has not been run-verified here). | Toolchain discovery, project scaffolding (`rai game init`), schema-validated `game.yaml`, safe no-shell subprocess invocation, consistent diagnostics (`E-GODOT-*`), and the same CLI (`rai game build android`) a web/backend target would use elsewhere in the same repository. |
| **Unity** | A mature, widely-adopted commercial engine with a huge asset/package ecosystem, batchmode CLI builds, and per-seat licensing. | **Implemented** (detection/module/license-aware only) — Unity 6000.5.7f1 is genuinely installed on this development machine, but unlicensed and missing its Android module; every build-affecting operation reports **Blocked** from real filesystem evidence, never attempting an unlicensed batchmode build. | Same coordination role as Godot above, once licensing/modules are in place — not yet exercised end to end. |
| **Unreal Engine** | A AAA-grade engine: Lumen/Nanite rendering and **World Partition** large-open-world streaming are real, purpose-built, production-proven systems — genuinely the strongest engine here for a large open world specifically. UAT/UBT (`RunUAT.bat`/`.sh`) provide real scriptable build automation. Requires an Epic account, the Epic Games Launcher, and a 30–100GB install. | **Implemented** (detection/`.uproject` validation only); every build-affecting operation reports **Blocked** — no Unreal installation exists in this environment (declined by the user when asked directly — see ADR 0020), not a capability gap in the adapter's own code. | Detection and `.uproject` structural checks today; the `GameEngineAdapter` contract is designed to carry a real build/export path once an installation exists to verify against — not built yet. |
| **Bevy** | A data-driven, Rust-native, open-source (MIT/Apache-2.0) game engine/ECS framework — no separate editor binary; a Bevy "project" is a Rust crate built with `cargo`. | **Implemented and verified end to end** — the only engine adapter with a real, automated, repeatable build-and-launch proof (`examples/bevy-2d-platformer`'s `OMNIFORGE_RUN_BEVY_E2E=1`-gated test; `examples/bevy-3d-thirdperson` verified once manually at addition time). This needed **zero new installs** on this machine, since Bevy is a normal Rust dependency — the same reason `rust-backend` needed no new toolchain. | Because Bevy *is* Cargo underneath, OmniForge's value here is thin on the build side (it still just runs `cargo build`/`cargo run`/`cargo test`) and mostly about CLI/workflow consistency: `rai game validate`/`build`/`test`/`info` work the same way across Bevy as they do across Godot, even though the underlying mechanism (Cargo vs. a Godot binary) is completely different per engine. |

**Honest summary for this category**: if the project's goal is a
large, production-grade open world, Unreal's World Partition/Nanite/
Lumen are a genuinely stronger foundation than anything OmniForge's own
`open-world-android` example builds on Godot's primitives (see
[ADR 0020](decisions/0020-game-engine-selection.md) for the detailed,
sourced comparison) — OmniForge did not choose Godot because it's
"better," it chose Godot because it is the only one of the four this
project's own environment could install and verify end to end without a
multi-day, multi-account commitment. None of the four engine adapters
make OmniForge a competitor to any of these engines; each adapter is
strictly a thinner automation layer in front of the real thing.

## Build and package tools: Cargo, npm, Gradle, CMake, Bazel

| Tool | What it actually is | Relationship to OmniForge |
|---|---|---|
| **Cargo** | Rust's own package manager and build tool — dependency resolution, compilation, testing, publishing. | OmniForge's own CLI and core are themselves a Cargo workspace, built with Cargo (see root `Cargo.toml`). Cargo is not something OmniForge replaces or wraps for Rust code generally — OmniForge's `rust-backend` adapter deliberately avoids a `Cargo.toml` for the single-file component it compiles (hand-rolling tiny JSON field reads rather than pulling in `serde_json`, see [ADR 0017](decisions/0017-rust-backend-adapter.md)), precisely so it stays a small, dependency-free `rustc`-only adapter rather than reimplementing what Cargo already does for a real Rust project. If a project's "backend" is actually a full Cargo workspace with dependencies, Cargo itself remains the correct tool to build it — OmniForge's narrow single-file convention is not a Cargo replacement. |
| **npm** (and Node's package ecosystem) | Node's package manager — dependency installation, scripts, the `package.json` convention. | OmniForge's `node-backend` and `typescript-backend` adapters are explicitly **zero-npm-dependency** by design (built-in `fs`/`path`/`child_process` only on the Node side; `tsc` resolved on demand for TypeScript) — this is a narrowness, not a feature claim that OmniForge replaces npm. A real Node backend with actual npm dependencies is not what either adapter's convention targets today. |
| **Gradle** | The real, industry-standard build tool for Android (and JVM projects generally) — dependency resolution, build variants, the Android Gradle Plugin. | OmniForge's `android-gradle` adapter is explicitly a thin, in-process Rust layer that **genuinely invokes a real, locally-discovered Gradle** (pinned AGP 8.7.3/Kotlin 2.0.21/compileSdk 36/JVM 17) — see [ADR 0011](decisions/0011-android-gradle-adapter.md). OmniForge does not reimplement anything Gradle does; it generates a minimal Gradle project, shells out to the real tool via the same no-shell/controlled-env/timeout discipline every adapter uses (`omni_adapter_api::process::run_tool`), and verifies the real APK that comes out. For any Android project more complex than one Activity, Gradle directly (via Android Studio or the CLI) remains the tool of record. |
| **CMake** | A cross-platform meta-build system for C/C++ (and other native languages), generating native build files for a chosen toolchain. | No relationship today — there is no C/C++ adapter in OmniForge (**Planned**, blocked on no C/C++ compiler being available on this development machine — see `IMPLEMENTATION_BLOCKERS.md`), and nothing about OmniForge's own build orchestration is CMake-based. A future C/C++ adapter would plausibly shell out to CMake the same way `android-gradle` shells out to Gradle, but that is speculative, not built. |
| **Bazel** | A hermetic, highly scalable, multi-language build system with a declarative dependency graph (`BUILD` files), remote caching/execution, used at large scale (Google-originated). | The closest real relative on the *build-orchestration* side — covered in depth in [why-omniforge.md](why-omniforge.md#where-omniforge-fits-relative-to-existing-tools). Bazel is far more mature on every axis that matters at scale: remote execution, file-level incremental builds, a huge rule ecosystem. OmniForge's local, content-addressed, per-target cache ([docs/caching.md](caching.md)) is a much smaller-scale version of the same idea, scoped to one project rather than a monorepo-wide target graph, with no remote execution and no sandboxed hermetic builds. OmniForge's differentiator isn't scale — it's that a target's *implementation choice* (which language/adapter builds it) is itself a declared part of the project contract, not just a build rule referencing an existing toolchain. |

## What OmniForge coordinates vs. what the underlying tool still does

This is the question that actually matters, restated plainly, because
every table above answers it piecemeal:

| Layer | Owned by OmniForge | Owned by the underlying tool |
|---|---|---|
| Project description | Yes — one `omni.yaml`, one component model, one CLI (`rai`) across every target. | No — `omni.yaml` doesn't replace `package.json`, `Cargo.toml`, `build.gradle`, or a `.uproject` file; each still exists where its own adapter needs it (e.g. the generated Android Gradle project, `examples/bevy-*`'s own `Cargo.toml`). |
| Dependency/build-order resolution across targets | Yes — the component graph, cycle detection, and cross-target build planning (`omni-core::resolver`/`graph`). | No change — within one target, the real toolchain's own dependency resolution (Cargo's crate graph, npm's `node_modules`, Gradle's dependency resolution) is untouched and still runs. |
| Compiling/transpiling/type-checking source | No — `omni-core` never parses a target language. | Yes, always — `rustc`, `tsc`, `javac`, `go build`, Gradle/AGP, or a game engine's own compiler/exporter does every bit of real language-specific work. |
| Rendering UI, simulating physics, playing audio | No — OmniForge has no rendering, physics, or audio engine of its own. | Yes — Godot/Unity/Unreal/Bevy, a real browser, or Android's own view system does all of this, exactly as it would with no OmniForge involved. |
| Dev-server/process lifecycle across targets | Yes — `rai dev` builds and starts every enabled target, manages a real child process (graceful-then-hard-kill shutdown), and picks/reports ports consistently. See [dev-workflow.md](dev-workflow.md). | Partially — the actual server (a Python/Node HTTP server, Godot's editor) is still the real tool; OmniForge supervises the process, it doesn't reimplement the server. |
| Build caching | Yes — one local, content-addressed cache keyed on real inputs (source bytes, declared contract, `public/` assets), shared across every target type. See [caching.md](caching.md). | No change — this doesn't disable or replace Cargo's/npm's/Gradle's own internal caching; it caches OmniForge's own notion of "this target's declared inputs haven't changed," one layer up. |
| Cross-target contract validation (declared API shape vs. real behavior) | Yes — `api-contract.json`, schema-validated at build time, checked against real HTTP responses in tests. See [api-contract-format.md](api-contract-format.md). | N/A — this is new coordination surface, not something any single-language tool provides across a frontend/backend boundary by default. |
| Version provenance (which OmniForge version created/last touched this project) | Yes — `omniforge.lock`/`PROJECT_INFO.md`, written by `rai create`, inspected via `rai project info/version/doctor/upgrade`. See [versioning.md](versioning.md#framework-version-vs-project-version). | N/A — this is specifically about OmniForge's own framework version, not the underlying language toolchain's version (which `rai doctor` reports separately). |
| Testing | Partial — `rai test` runs a real per-target test command, either explicit config or a documented convention (`cargo test`, `go test`, `npm test`, `pytest`/`unittest`), and reports results in one schema-validated `dist/test-report.json`. | Yes, always — the actual test runner is still `cargo test`/`go test`/`npm test`/`pytest`; `rai test` only unifies *invoking and reporting* across targets, never replaces a language's own test framework. See [testing.md](testing.md). |

## Where combining makes sense

The honest cases where "use OmniForge *and* a direct framework" beats
either alone, today:

- A project with a genuinely static marketing/docs page (`web-static`)
  alongside a real backend service in Python, Node, or Go, where the
  value is "one CLI, one dev-server lifecycle, one declared contract" —
  this is exactly `examples/hello-fullstack`, real and tested today.
- A project that wants an Android build alongside a backend service in
  one repository and one CLI invocation, accepting `android-gradle`'s
  current one-screen scope — not a substitute for a real multi-screen
  Android app built directly in Android Studio.
- A Rust-native game (Bevy) that also ships a companion static web page
  (e.g. a landing page or a web-based save-file viewer) — both targets
  build through the same `rai build all`, even though the game itself
  is "just Cargo" underneath.

See [WHEN_TO_USE_OMNIFORGE.md](WHEN_TO_USE_OMNIFORGE.md) for the fuller
decision guide, including the cases where OmniForge should **not** be
used at all.
