# OmniForge

[![CI](https://github.com/shariful-islam-raiyan/Omni-Forge/actions/workflows/ci.yml/badge.svg)](https://github.com/shariful-islam-raiyan/Omni-Forge/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](rust-toolchain.toml)

Created by [Shariful Islam Raiyan](https://github.com/shariful-islam-raiyan) · CLI: `rai` (previously `omni` — see [migration guide](docs/migration-omni-to-rai.md))

**A language-neutral build-orchestration framework: one project
specification, one component/contract system, one CLI — multiple build
targets, each produced by a dedicated adapter.**

OmniForge is not a Rust framework, a JavaScript framework, or a Python
framework. Rust currently implements the *core engine and CLI* — the part
that loads your project, validates it, resolves dependencies, and
orchestrates a build — while *adapters* do the actual language-specific
work (rendering a web template, running a Python script, and so on).
Nothing about the project format, the component model, or the adapter
protocol is Rust-specific; a future adapter can be written in any
language that can be spawned as a process and speak the documented wire
protocol.

---

## Table of contents

- [Documentation and learning resources](#documentation-and-learning-resources)
- [What OmniForge is](#what-omniforge-is)
- [Vision and design philosophy](#vision-and-design-philosophy)
- [Why OmniForge exists](#why-omniforge-exists)
- [How this differs from using each tool directly](#how-this-differs-from-using-each-tool-directly)
- [Comparison with other tools](#comparison-with-other-tools)
- [When to use OmniForge](#when-to-use-omniforge)
- [What OmniForge actually gives you](#what-omniforge-actually-gives-you)
- [Architecture overview](#architecture-overview)
- [Current implementation status](#current-implementation-status)
- [Supported targets and languages](#supported-targets-and-languages)
- [Explicitly unsupported / planned](#explicitly-unsupported--planned)
- [Project structure](#project-structure)
- [Installation](#installation)
- [Requirements and prerequisites](#requirements-and-prerequisites)
- [Quick start](#quick-start)
- [CLI command reference](#cli-command-reference)
- [Example walkthrough: a static site](#example-walkthrough-a-static-site)
- [Node.js backend walkthrough](#nodejs-backend-walkthrough)
- [Full-stack walkthrough: web + Python backend](#full-stack-walkthrough-web--python-backend)
- [Android walkthrough: a real, built APK](#android-walkthrough-a-real-built-apk)
- [Game development: a real, multi-engine game-development ecosystem](#game-development-a-real-multi-engine-game-development-ecosystem)
- [Adapter architecture and extension guide](#adapter-architecture-and-extension-guide)
- [Components and the API contract format](#components-and-the-api-contract-format)
- [Building, developing, testing, and cleaning](#building-developing-testing-and-cleaning)
- [Troubleshooting](#troubleshooting)
- [Contributing](#contributing)
- [Roadmap](#roadmap)
- [License](#license)
- [Acknowledgements](#acknowledgements)

---

## Documentation and learning resources

This README is a landing page, not the full manual — it stays
deliberately short on anything that has a better, deeper home:

- **[Documentation website](https://shariful-islam-raiyan.github.io/Omni-Forge/)** —
  the same documentation below, as a searchable, navigable site (build
  it yourself with `mkdocs serve`/`mkdocs build` if the hosted version
  isn't deployed yet — see [docs/NEW_MAINTAINER_HANDOFF.md](docs/NEW_MAINTAINER_HANDOFF.md#documentation-website)).
- **[Tutorials](docs/tutorials/README.md)** — 40 hands-on tutorials,
  with [goal-oriented learning paths](docs/tutorials/LEARNING_PATHS.md)
  (web, backend, mobile/desktop, game development, contributing).
- **[Why OmniForge](docs/why-omniforge.md)**, **[Comparison](docs/COMPARISON.md)**,
  **[Benefits](docs/BENEFITS.md)**, **[When to Use OmniForge](docs/WHEN_TO_USE_OMNIFORGE.md)** —
  an honest accounting of what this is for, fairly compared against
  Next.js/React/Vue/Angular/Svelte, Flutter/React Native/Kotlin
  Multiplatform, native Android/iOS, Electron/Tauri, Express/NestJS/
  Django/FastAPI/Spring Boot, Godot/Unity/Unreal/Bevy, and Cargo/npm/
  Gradle/CMake/Bazel — including where each of those remains the
  better choice.
- **[Developer Guide](docs/DEVELOPER_GUIDE.md)** and the rest of the
  developer/maintainer handbook ([Development Setup](docs/DEVELOPMENT_SETUP.md),
  [Testing Guide](docs/TESTING_GUIDE.md), [Debugging Guide](docs/DEBUGGING_GUIDE.md),
  [Architecture Deep Dive](docs/ARCHITECTURE_DEEP_DIVE.md),
  [Adapter API Reference](docs/ADAPTER_API_REFERENCE.md)) — everything
  needed to build, test, debug, and extend OmniForge without asking the
  original author.
- **Extension guides**: [Adding a Language](docs/ADDING_A_LANGUAGE.md),
  [Adding an Adapter](docs/ADDING_AN_ADAPTER.md),
  [Adding a Platform](docs/ADDING_A_PLATFORM.md),
  [Adding a Game Engine](docs/ADDING_A_GAME_ENGINE.md),
  [Adding a CLI Command](docs/ADDING_A_CLI_COMMAND.md),
  [Adding a Core Feature](docs/ADDING_A_CORE_FEATURE.md).
- **[Example catalog](docs/EXAMPLES.md)** — every example under
  `examples/`, what it proves, and its real verification status.
- **[Roadmap](ROADMAP.md)** — what's done, what's open, and how to pick
  up an item as a contributor; **[docs/roadmap.md](docs/roadmap.md)**
  is the exhaustive, item-by-item version behind it.
- **Contributing**: [CONTRIBUTING.md](CONTRIBUTING.md) first, then
  [First Contribution](docs/FIRST_CONTRIBUTION.md),
  [Issue Reporting](docs/ISSUE_REPORTING.md),
  [Pull Request Guide](docs/PULL_REQUEST_GUIDE.md), and
  [Project Governance](docs/PROJECT_GOVERNANCE.md) for how review,
  merging, and GitHub permissions actually work here.
- **Versioning and releases**: [versioning.md](docs/versioning.md),
  [COMPATIBILITY.md](docs/COMPATIBILITY.md),
  [MIGRATIONS.md](docs/MIGRATIONS.md),
  [RELEASE_PROCESS.md](docs/RELEASE_PROCESS.md).
- **Taking over maintenance?** Start at
  [docs/NEW_MAINTAINER_HANDOFF.md](docs/NEW_MAINTAINER_HANDOFF.md) and
  [docs/REPOSITORY_MAP.md](docs/REPOSITORY_MAP.md).

## What OmniForge is

A project describes itself once, in `omni.yaml`: a set of **components**
(small units of UI or service logic) and a set of **targets** (`web`,
`backend`, and names reserved for future platforms). Each enabled target
names an **adapter** — the thing that actually knows how to turn a
component into real output for that target. The core engine
(`omni-core`) never parses JavaScript, Python, or any other language; it
only understands OmniForge's own versioned specification documents
(`omni.yaml`, `component.yaml`, `adapter.yaml`, …) and delegates every
piece of real work to an adapter through a documented interface
(`omni-adapter-api`).

Today, nine real adapters exist, covering three adapter *styles*:

- **In-process** — runs directly inside the `rai` binary, no subprocess.
  **`web-static`** renders a small, deliberately non-Turing-complete
  `{{field}}` template into a real static website (HTML/CSS/JS), every
  input HTML-escaped.
- **Out-of-process** — spawns a real interpreter, speaking a versioned
  JSON protocol over stdin/stdout, to validate and execute a real backend
  script and package it into a runnable artifact: **`python-backend`**
  (real Python 3), **`node-backend`** (real Node.js), and
  **`typescript-backend`** (real `tsc` type-checking + compile, then
  real Node execution — not just transpiling).
- **In-process, shelling out to a real external build tool** — the
  adapter's own decision-making is in-process Rust, but it genuinely
  invokes a real external compiler/build tool: **`android-gradle`**
  (real Gradle → a real, verified debug APK), **`go-backend`** (real
  `go build` → a real native executable, run directly, no interpreter),
  **`rust-backend`** (real `rustc` → a real native executable, run
  directly — the same shape as `go-backend`, needing no new toolchain
  since Rust is this project's own hard dependency), **`java-backend`**
  (real `javac` → real `.class` bytecode, run directly with `java -cp`,
  no interpreter running untrusted source), and **`windows-desktop`**
  (real `rustc` → a real native Windows executable, run directly) —
  the first non-web/backend/Android target.

The `rai` CLI ties this together: it validates your project, resolves
which component implements which target, builds (with a real
content-addressed local cache, optionally in parallel across independent
targets), and runs a **unified development server** that builds and
serves every enabled target at once, managing a real backend process
with graceful shutdown.

## Vision and design philosophy

The long-term goal is a single, language-neutral project system that can
orchestrate building, testing, running, and packaging applications across
multiple languages and platforms through adapters — without ever asking
you to rewrite your application logic in the orchestrator's own language.

Concretely, that means:

- **The core stays language-neutral, permanently.** `omni-core` and
  `omni-adapter-api` must never need to understand JavaScript, Python,
  Go, or any other target language's syntax. If a feature requires that,
  it belongs in an adapter, not the core — this is an enforced project
  rule, not a suggestion (see [CONTRIBUTING.md](CONTRIBUTING.md)).
- **Everything has a versioned schema and a stable contract.** Every
  document OmniForge reads or writes (`omni.yaml`, `component.yaml`,
  `adapter.yaml`, build reports, the adapter wire protocol) is versioned
  JSON Schema, validated before use, with an explicit compatibility
  policy for the next version.
- **Honest status over impressive claims.** A feature is "Implemented"
  only once it has a passing test exercising the real thing (a real
  subprocess, a real HTTP request, a real browser) — never because a type
  or a manifest entry exists. See
  [Current implementation status](#current-implementation-status).
- **No sandboxing claims without a sandbox.** Where a real security
  boundary doesn't exist yet, the documentation says so explicitly rather
  than implying one. See [docs/security-model.md](docs/security-model.md).

## Why OmniForge exists

Modern applications routinely span more than one language and runtime —
a web frontend, a backend service, sometimes a mobile or desktop client —
each with its own build tool, its own configuration format, its own way
of expressing "build this," "run this for development," and "here's what
went wrong." Keeping these in sync (ports, contracts, build order,
dev-server lifecycles) is usually solved per-project, by hand, with
scripts that don't generalize.

OmniForge's bet is that the *coordination* layer — project
structure, component boundaries, dependency resolution, build caching,
dev-server lifecycle management, and a declared contract between pieces
written in different languages — is largely language-independent, and
can be built once, correctly, with real tests, instead of being
re-invented per project or per language ecosystem.

For a longer, honest comparison against Flutter, React Native, Electron,
Tauri, Bazel, Nx, and Turborepo — what each actually solves, where
OmniForge fits, and what's real today versus planned — see
[docs/why-omniforge.md](docs/why-omniforge.md).

## How this differs from using each tool directly

Nothing above replaces your language's own compiler, bundler, or test
runner — an adapter *calls* those. What OmniForge adds on top:

| Without OmniForge | With OmniForge |
|---|---|
| Each language's tool has its own config format, invoked separately. | One project file (`omni.yaml`) describes every target; one CLI (`rai`) drives all of them. |
| Starting a frontend dev server and a backend dev server is two terminals, two manual steps, and you track ports yourself. | `rai dev` builds and starts every enabled target at once, auto-picks free ports (or lets you pin them), prints each one's URL, and stops everything cleanly on Ctrl-C — including a real graceful-then-hard-kill shutdown of the backend process. |
| "Does the frontend's expected API shape match what the backend actually returns?" is usually checked by hand or not at all. | A declared contract (`api-contract.json`) is schema-validated as part of the build and checked against real HTTP responses in tests — see [Components and the API contract format](#components-and-the-api-contract-format). |
| A stale build cache serving wrong output is a per-tool, per-project risk you manage yourself. | One content-addressed cache, with a documented, tested key (component source, entry file, declared contract, `public/` assets) — editing any of those busts the cache. |
| Partial build failures (one target broken, others fine) often abort everything or require custom scripting. | `rai build all`/`rai dev` report each target's status independently; one target failing doesn't erase another's output. |

What OmniForge does **not** do: replace your compiler/bundler, run
arbitrary code in any language you point it at, or provide a sandboxed
execution environment. See [Limitations](#explicitly-unsupported--planned)
and [docs/security-model.md](docs/security-model.md).

## Comparison with other tools

[docs/COMPARISON.md](docs/COMPARISON.md) is a full reference table
against Next.js, React, Vue, Angular, Svelte, Flutter, React Native,
Kotlin Multiplatform, native Android/iOS, Electron, Tauri, Qt, .NET
MAUI, Express, NestJS, Django, FastAPI, Spring Boot, Go, Godot, Unity,
Unreal, Bevy, Cargo, npm, Gradle, CMake, and Bazel — organized by
category, with an explicit "what OmniForge coordinates vs. what the
underlying tool still does" table. None of these tools are presented as
replaceable by OmniForge; most solve a problem OmniForge doesn't even
attempt. [docs/why-omniforge.md](docs/why-omniforge.md) covers the same
ground in narrower, more narrative form for the handful of closest
relatives (Flutter, React Native, Electron/Tauri, Bazel, Nx/Turborepo).

## When to use OmniForge

[docs/WHEN_TO_USE_OMNIFORGE.md](docs/WHEN_TO_USE_OMNIFORGE.md) is a
scenario-by-scenario decision guide — each scenario backed by a real
example in this repository — covering when OmniForge's coordination
layer genuinely helps, when a direct framework is the better (or only)
choice, and when combining OmniForge with a framework it doesn't
replace makes sense.

## What OmniForge actually gives you

[docs/BENEFITS.md](docs/BENEFITS.md) lists every real, implemented
benefit (unified project description, the adapter architecture, reused
orchestration primitives, the build cache, version provenance, CLI
tooling, extensibility) with the test or ADR backing each claim, and an
equally honest "costs and trade-offs" section — the learning curve,
the toolchains you still have to install yourself, narrower per-target
capability than the native tool, and cases where adopting OmniForge
adds complexity a single-language project doesn't need.

## Architecture overview

```
omni.yaml ──► omni-core (load, validate, discover, resolve, plan, cache)
                   │
                   ▼
    omni-adapter-api (Adapter trait + out-of-process execution engine
                       + long-lived dev-server process manager)
                   │
          ┌────────┴─────────┐
          ▼                  ▼
  omni-web-adapter     python-backend adapter
  (in-process Rust)    (spawned Python process, JSON over stdio)
          │                  │
          ▼                  ▼
   dist/web/*          dist/backend/* (incl. a runnable package)
          └────────┬─────────┘
                    ▼
            dist/build-report.json

rai dev: builds every enabled target the same way, then either serves
it (web-like targets, in-process static server) or starts it as a real,
supervised child process (an adapter-declared "dev" capability) — both
stopped cleanly on Ctrl-C.
```

Full details, including a data-flow diagram and the rationale behind
specific design trade-offs, are in [docs/architecture.md](docs/architecture.md).
Key design decisions are recorded as ADRs in
[docs/decisions/](docs/decisions/).

## Current implementation status

Status definitions (used consistently across this README and
`docs/roadmap.md`): **Implemented** — has passing tests and works today.
**Partial** — the type/field/hook exists and is exercised, but the
behavior it implies isn't fully realized. **Planned** — designed or
discussed, nothing built. **Blocked** — needs a decision or external
resource this project doesn't have yet.

| Area | Status | Notes |
|---|---|---|
| Core engine (load/validate/discover/resolve/cache/diagnostics) | Implemented | `crates/omni-core`, 44 unit tests |
| Adapter interface + out-of-process execution engine | Implemented | `crates/omni-adapter-api` |
| `web-static` adapter | Implemented | In-process, escaped-template rendering only |
| `python-backend` adapter | Implemented | Real Python subprocess, stdlib-only |
| `node-backend` adapter | Implemented (Windows verified; macOS/Linux unverified) | Real Node.js subprocess, zero npm dependencies; same `backend` target as `python-backend` — see [ADR 0012](docs/decisions/0012-node-backend-adapter.md) and `examples/hello-node` |
| `typescript-backend` adapter | Implemented (Windows verified; macOS/Linux unverified) | Real `tsc` type-checking (not just transpiling) + compile + real Node execution, same `backend` target — see [ADR 0013](docs/decisions/0013-typescript-backend-adapter.md) and `examples/hello-typescript` |
| `go-backend` adapter | Implemented (Windows verified; macOS/Linux unverified) | Real `go build` to a genuine native executable, run directly (no interpreter) — see [ADR 0015](docs/decisions/0015-go-backend-adapter.md) and `examples/hello-go` |
| `rust-backend` adapter | Implemented | Real `rustc` to a genuine native executable, run directly (no interpreter) — needs no new toolchain, Rust is this project's own hard dependency; see [ADR 0017](docs/decisions/0017-rust-backend-adapter.md) and `examples/hello-rust` |
| `java-backend` adapter | Implemented (Windows verified; macOS/Linux unverified) | Real `javac` to real `.class` bytecode, run directly with a real `java -cp` (no interpreter running untrusted source) — see `examples/hello-java` |
| `android-gradle` adapter | Implemented (Windows verified; macOS/Linux unverified) | Real Gradle invocation produces a real, verified debug APK; see [ADR 0011](docs/decisions/0011-android-gradle-adapter.md) and `examples/hello-android` |
| Unified `rai dev` (multi-target, real process lifecycle) | Implemented | Graceful-then-hard-kill shutdown, verified against the real compiled binary with a genuine OS signal |
| API contract format + validation | Implemented | A **custom** format (not OpenAPI — see below), with build-time validation and reusable request/response validators |
| Full-stack example (web ↔ backend over a declared contract) | Implemented | `examples/hello-fullstack`, checked at the HTTP, process-lifecycle, and real-browser levels |
| Local build cache | Implemented | Content-addressed, scoped (see [docs/caching.md](docs/caching.md)) |
| Component composition (one component's rendered output embedded in another's) | Implemented | `composes` in `component.yaml`; `web-static` only; see [ADR 0010](docs/decisions/0010-component-composition-via-slots.md) and `examples/navbar-demo` |
| Component outputs + sibling output references + events | Implemented | An output relabels one declared input (`{{input_name}}`, validated); a composed sibling slot may consume it via `${slot.output}`, resolved in dependency order with real cycle detection; a declared event becomes a real `data-omni-event="name"` attribute via `{{on:name}}` — not wired to any behavior, since there's no JS runtime. See [ADR 0018](docs/decisions/0018-component-outputs-and-events.md) and `examples/component-contracts-demo` |
| SEO foundations (metadata, canonical, Open Graph, `robots.txt`, `sitemap.xml`, minimal JSON-LD, `rai seo check`/`report`) | Implemented | Honestly scoped to `web-static`'s real one-page output — see [ADR 0014](docs/decisions/0014-seo-foundations.md) and [docs/seo.md](docs/seo.md) |
| `rai test` | Implemented (project-config + convention detection; no adapter-native `test` operation yet) | Real per-target test execution: explicit `test.targets.<name>` command, or a documented convention (`cargo test`, `go test ./...`, `npm test`, `pytest`/`unittest discover`) — never fakes a pass when neither applies. See [docs/testing.md](docs/testing.md) |
| Parallel build scheduling across targets | Implemented | `omni.yaml`'s `build.parallel: true` builds independent targets concurrently (one OS thread each); default stays `false` (sequential, unchanged). Does not parallelize within one target's own component graph yet |
| Third-party adapter trust/enablement | Planned | Only adapters this repository ships and reviews can run today |
| Adapter sandboxing beyond argv/env/cwd/timeout | Blocked | No third-party adapter exists yet to sandbox; see security model |
| Desktop targets (Windows/Linux/macOS) | Windows: Implemented (Windows verified). Linux/macOS: Planned | `windows-desktop` adapter (Rust, compiles + runs a real native `.exe`) — see [ADR 0016](docs/decisions/0016-windows-desktop-adapter.md) and `examples/hello-windows` (console) / `examples/hello-windows-gui` (a real Win32 `MessageBoxW` dialog, same unmodified adapter — see [ADR 0019](docs/decisions/0019-windows-gui-via-template-not-a-new-adapter.md)). Linux/macOS have no adapter — this machine cannot build or verify either OS |
| Android target | Implemented (Windows verified; macOS/Linux unverified) | `android-gradle` adapter — real Gradle build, real APK, see [ADR 0011](docs/decisions/0011-android-gradle-adapter.md) |
| iOS target | Planned | Vocabulary only, no adapter — genuinely requires a macOS/Xcode environment this project's development machine (Windows) does not have |
| Additional language adapters (C/C++/Kotlin/Dart/Swift/COBOL) | Planned | `ProcessAdapter` is language-neutral and reusable — proven by `node-backend`/`typescript-backend`/`go-backend`/`rust-backend`/`java-backend` (above); each of these others needs a toolchain this development machine does not have |
| Real OpenAPI 3.1 document support | Planned | The current contract format is deliberately smaller and custom instead — see [ADR 0008](docs/decisions/0008-api-contract-is-a-custom-format.md) |
| Game project schema + `GameEngineAdapter` contract (`rai game *`) | Implemented | `specs/game-project.schema.json`, `crates/omni-game-api`; see [docs/game-development/overview.md](docs/game-development/overview.md) |
| `godot` game-engine adapter | Implemented; engine-invocation **verification Blocked** | Real toolchain discovery, structural validation, and artifact verification all tested now; real Godot CLI invocation untested — Godot is not installed on this development machine. See [ADR 0020](docs/decisions/0020-game-engine-selection.md) |
| `unreal` game-engine adapter | Implemented (detection/`.uproject` validation only); every build-affecting operation **Blocked** | No Unreal Engine installation in this environment — see ADR 0020 |
| `bevy` game-engine adapter | **Implemented and verified end to end** | Real `cargo check`/`build`/`test` invocation; a real Windows `.exe` was built and launched this session with zero new installs (Bevy is a Rust crate) — see `examples/bevy-2d-platformer`/`examples/bevy-3d-thirdperson` |
| `unity` game-engine adapter | Implemented (detection/module/license-aware only); every build-affecting operation **Blocked** | Unity 6000.5.7f1 is genuinely installed on this machine but has no activated license and no Android module — real filesystem checks, never attempts an unlicensed batchmode build |
| `examples/open-world-android` (original GTA-inspired vertical slice) | Implemented; **run-verification Blocked** | Real Godot project files (world, player, vehicle, NPCs, mission, mobile HUD, save/load) that have not been opened/run in a real Godot editor this session |
| `examples/bevy-2d-platformer`, `examples/bevy-3d-thirdperson` | **Implemented, built, and launched** | Two real Bevy starters, both genuinely compiled and run this session — see their own READMEs for exact evidence |
| `docs/game-types/` (20 genre guides) + `docs/game-systems/` (20 system guides) | Implemented | Each honest about implemented vs. planned per genre/system; see [docs/game-development/README.md](docs/game-development/README.md) |

The full, continuously-updated, item-by-item table (every row backed by a
file and a test) is [docs/roadmap.md](docs/roadmap.md) — treat this
README's table as a summary, that one as the source of truth.

## Supported targets and languages

| Target name | Adapter | Status | What it actually produces |
|---|---|---|---|
| `web` | `web-static` | **Implemented** | A real static site: HTML rendered from escaped templates, copied CSS/JS/assets, a build manifest |
| `backend` | `python-backend` | **Implemented** | A real, packaged, runnable Python application (`app/`, `run.sh`/`run.bat`, captured output) — requires a Python 3 interpreter on `PATH` |
| `backend` | `node-backend` | **Implemented** (Windows verified; macOS/Linux unverified) | A real, packaged, runnable Node.js application, same artifact layout as `python-backend` — requires a Node.js interpreter on `PATH`; see [ADR 0012](docs/decisions/0012-node-backend-adapter.md) |
| `backend` | `typescript-backend` | **Implemented** (Windows verified; macOS/Linux unverified) | Real `tsc` type-checking + compile + Node execution — requires Node.js + npm (TypeScript itself resolved on demand); see [ADR 0013](docs/decisions/0013-typescript-backend-adapter.md) |
| `backend` | `go-backend` | **Implemented** (Windows verified; macOS/Linux unverified) | A real, standalone native executable, compiled by a real `go build` and run directly — requires a Go toolchain on `PATH`; see [ADR 0015](docs/decisions/0015-go-backend-adapter.md) |
| `backend` | `rust-backend` | **Implemented** | A real, standalone native executable, compiled by a real `rustc` and run directly — requires no new toolchain (Rust is this project's own hard dependency); see [ADR 0017](docs/decisions/0017-rust-backend-adapter.md) |
| `backend` | `java-backend` | **Implemented** (Windows verified; macOS/Linux unverified) | Real, compiled `.class` bytecode, run directly with `java -cp` — requires a JDK (`javac` + `java`) on `PATH`; see `examples/hello-java` |
| `android` | `android-gradle` | **Implemented** (Windows verified; macOS/Linux unverified) | A real, debug-signed APK — requires a real local Android SDK, JDK, and a discoverable Gradle distribution (`rai doctor` reports exactly what was found); see [ADR 0011](docs/decisions/0011-android-gradle-adapter.md) |
| `windows` | `windows-desktop` | **Implemented** (Windows verified) | A real native Windows executable (PE32+), compiled by a real `rustc` and genuinely run — console only, no GUI window; requires a Rust toolchain on `PATH` (always true if you can build `rai` itself); see [ADR 0016](docs/decisions/0016-windows-desktop-adapter.md) |
| `ios`, `linux`, `macos` | — | **Not implemented** | These are valid target *names* (so `omni.yaml` won't reject them for existing), but enabling one with no adapter correctly fails with `E-BUILD-ADAPTER-UNAVAILABLE` rather than pretending to succeed |

Game-engine orchestration (`rai game *`, not routed through `targets:` —
see [docs/game-development/overview.md](docs/game-development/overview.md)):

| Engine | Adapter | Status | What it actually produces |
|---|---|---|---|
| Godot | `godot` | **Implemented**; engine-invocation verification **Blocked** (Godot not installed here) | Structural validation and artifact inspection work now; a real Android/Windows export requires a real local Godot install, which this development machine doesn't have |
| Unreal | `unreal` | **Implemented** (detection/`.uproject` validation only) | Every build-affecting operation reports BLOCKED — no Unreal installation in this environment |
| Bevy | `bevy` | **Implemented and verified end to end** | A real Windows `.exe`, genuinely built (`cargo build`) and launched, with zero new installs. `examples/bevy-2d-platformer` has a repeatable, gated E2E test (`OMNIFORGE_RUN_BEVY_E2E=1`) re-confirmed 2026-12-03; `examples/bevy-3d-thirdperson` was verified once, manually, when added, and isn't yet covered by that same automated test |
| Unity | `unity` | **Implemented** (detection/module/license-aware only) | Unity 6000.5.7f1 is genuinely installed but unlicensed with no Android module; every build-affecting operation reports BLOCKED from real filesystem evidence, never attempting an unlicensed batchmode build |

OmniForge's vocabulary is intentionally broader than its current adapter
set — see [Explicitly unsupported / planned](#explicitly-unsupported--planned).

## Explicitly unsupported / planned

To be unambiguous about what **not** to expect from the current release:

- **Windows desktop support is real but narrow; iOS, Linux desktop, and
  macOS desktop have no adapter at all.** `windows-desktop` builds a
  real, verified native executable (console only, no GUI window) — see
  [ADR 0016](docs/decisions/0016-windows-desktop-adapter.md) and
  `examples/hello-windows`. Enabling `ios`/`linux`/`macos` still produces
  an honest `unsupported` build result, never a fake success: iOS
  genuinely requires a macOS/Xcode environment, and Linux/macOS desktop
  genuinely require that OS to build and verify — none available on
  this project's (Windows) development machine — so none of the three
  was attempted; see [docs/roadmap.md](docs/roadmap.md).
- **Android support is real but narrow.** `android-gradle` builds a
  real, verified debug APK with exactly one `Activity`/one `TextView`
  from a component's declared message — no emulator/device install, no
  release signing, no `.aab` output, and not a UI framework. See
  [ADR 0011](docs/decisions/0011-android-gradle-adapter.md).
- **No Dart, C, C++, Java, Swift, or COBOL adapter exists** — each needs a
  toolchain this development machine does not have (verified by direct
  probing, not assumed; see `IMPLEMENTATION_BLOCKERS.md`).
  `ProcessAdapter` (the out-of-process execution mechanism) is
  language-neutral and designed to be reused for any of these — proven
  concretely by `node-backend`, `typescript-backend`, `go-backend`, and
  `rust-backend` (four independent out-of-process adapters requiring zero
  changes to `omni-adapter-api`'s public surface; see
  [ADR 0012](docs/decisions/0012-node-backend-adapter.md)/
  [ADR 0013](docs/decisions/0013-typescript-backend-adapter.md)/
  [ADR 0015](docs/decisions/0015-go-backend-adapter.md)/
  [ADR 0017](docs/decisions/0017-rust-backend-adapter.md), the last two of
  which — unlike the first two — compile to a real native executable
  and run it directly, no interpreter involved) — but none of the
  *remaining* languages above has actually been built and tested yet.
  (Kotlin is used by the real `android-gradle` adapter above, but only to
  generate one fixed Activity template — not as a general-purpose adapter
  language.)
- **The web adapter is not a React/Vue/Angular/Flutter-style component
  framework.** It renders a deliberately tiny, non-Turing-complete
  `{{field}}` substitution template — no virtual DOM, no client-side
  router, no component lifecycle, no JSX/hooks equivalent. See
  [ADR 0003](docs/decisions/0003-template-only-rendering.md) for why.
- **The API contract format is not OpenAPI 3.1 compatible**, and does
  not claim to be. An earlier description of it that way was inaccurate
  and has been corrected — see
  [ADR 0008](docs/decisions/0008-api-contract-is-a-custom-format.md) for
  exactly why (no `openapi` field, no `content`/media-type wrapping,
  JSON Schema draft-07 rather than OpenAPI 3.1's 2020-12-based dialect).
  It's a small, custom, OpenAPI-*inspired* format.
- **No third-party or dynamically-loaded adapters.** Both shipped
  adapters are reviewed code embedded in this repository and binary at
  compile time. Nothing is discovered on disk or downloaded.
- **No sandboxing beyond argv/environment/working-directory/timeout
  control.** An adapter's child process runs with the same privileges as
  the `rai` CLI itself — see [docs/security-model.md](docs/security-model.md).

See [docs/roadmap.md](docs/roadmap.md) for the full breakdown and
[ROADMAP.md](ROADMAP.md) for the high-level direction.

## Project structure

This section covers the OmniForge *repository's* own structure. For what
`rai create` generates and how a generated project's `omni.yaml` is laid
out, see [docs/project-structure.md](docs/project-structure.md).

```
specs/                     Versioned JSON Schemas for every document type
                            OmniForge reads (omni.yaml, component.yaml,
                            adapter.yaml, the web app manifest, build
                            reports, the API contract format).
crates/omni-core/          Language-neutral spec types, validation,
                            component discovery, dependency graph,
                            resolver, build cache, path-safety primitives.
crates/omni-adapter-api/   The Adapter trait, the out-of-process
                            execution engine (process.rs), the long-lived
                            dev-server process manager (devserver.rs),
                            the wire protocol types, and adapter
                            conformance checks.
crates/omni-web-adapter/   The web-static adapter: template rendering,
                            asset copying, build-manifest generation.
crates/omni-cli/           The `rai` binary (and a lib target, for
                            white-box adapter tests): command wiring,
                            the build orchestrator, the unified dev-
                            process runtime (devrun.rs), the dev-mode
                            static file server, and the python-backend
                            adapter's Rust-side wiring, plus the
                            node-backend adapter's equivalent wiring.
adapters/web-static/       The web-static adapter's manifest.
adapters/python-backend/   The python-backend adapter's manifest AND its
                            actual implementation — a real, stdlib-only
                            Python script, embedded into the rai binary
                            at compile time.
adapters/node-backend/     The node-backend adapter's manifest AND its
                            actual implementation — a real, dependency-free
                            Node.js script, embedded into the rai binary
                            at compile time; see ADR 0012.
adapters/typescript-backend/ Same shape, real tsc type-checking + compile
                            before Node execution; see ADR 0013.
adapters/go-backend/       Same shape, real go build to a native
                            executable, run directly (no interpreter);
                            see ADR 0015.
adapters/rust-backend/     Same shape, real rustc to a native executable,
                            run directly (no interpreter); see ADR 0017.
adapters/windows-desktop/  The windows-desktop adapter's manifest.
templates/basic/           What `rai create` scaffolds — also embedded
                            into the binary at compile time.
examples/hello-web/        A complete, buildable web example project.
examples/hello-backend/    A complete, buildable backend example project
                            (python-backend).
examples/hello-node/       A complete, buildable backend example project
                            (node-backend) — same shape as hello-backend,
                            different interpreter.
examples/hello-typescript/ A complete, buildable backend example project
                            (typescript-backend) — real tsc type-checking.
examples/hello-go/         A complete, buildable backend example project
                            (go-backend) — a real compiled native binary.
examples/hello-rust/       A complete, buildable backend example project
                            (rust-backend) — a real compiled native binary.
examples/hello-windows/    A complete, buildable windows-desktop example
                            — a real compiled, executed native .exe.
examples/hello-fullstack/  Web + backend together, one API contract, a
                            real browser-side API client — see its README.
examples/navbar-demo/      Component composition: a ui.page component
                            embeds a reusable ui.navbar component's
                            rendered output via 'composes' — see its
                            README and ADR 0010.
examples/component-contracts-demo/ Component outputs consumed by a
                            sibling composed slot via '${slot.output}',
                            plus a declared event emitted as a real
                            data-omni-event attribute — see ADR 0018.
examples/hello-android/    A real, buildable Android app (one Activity,
                            one TextView) via the android-gradle adapter
                            — see its README and ADR 0011.
crates/omni-android-adapter/ The android-gradle adapter: toolchain
                            discovery (SDK/JDK/Gradle), Gradle project
                            generation, Kotlin-string templating, and a
                            real Gradle invocation + APK verification.
adapters/android-gradle/   The android-gradle adapter's manifest.
crates/omni-windows-adapter/ The windows-desktop adapter: Rust-string
                            templating (rust_template.rs, a sibling of
                            kotlin.rs), a real rustc invocation, and real
                            execution of the compiled native executable;
                            see ADR 0016.
integration-tests/browser/ The real-browser (Playwright) E2E suite —
                            additive, Node-based, outside `cargo test`.
fixtures/                  Static valid/invalid omni.yaml fixtures used
                            by tests.
docs/                      Architecture, specs, protocol, security,
                            roadmap, and numbered Architecture Decision
                            Records (docs/decisions/).
```

## Installation

OmniForge ships as a single, self-contained binary (`rai`) — every
adapter manifest, the Python adapter's script, every JSON Schema, and
the project templates `rai create` scaffolds are **embedded into the
binary at compile time** (`include_str!`, not read from disk at
runtime). This was verified directly: building from a plain copy of this
repository placed in an unrelated directory, with no relationship to the
original checkout, and running the resulting binary from a third,
unrelated directory — `rai --version`, `doctor`, `adapter list`,
`create`, `check`, `build`, and `dev` all worked correctly with nothing
but the installed executable.

### Option 1: `cargo install` from GitHub (recommended for most users)

Requires a stable [Rust toolchain](https://rustup.rs) (Cargo included).
No separate clone, no navigating into crate directories:

```sh
cargo install --git https://github.com/shariful-islam-raiyan/Omni-Forge --branch main omni-cli
rai --version
rai doctor
rai create my-project
cd my-project
rai check
rai build web
rai dev
```

This clones the repository to a temporary build directory, compiles the
`omni-cli` package (and, with it, `omni-core`/`omni-adapter-api`/
`omni-web-adapter`), and installs the resulting `rai` binary to Cargo's
install root (`~/.cargo/bin` by default — make sure that's on your
`PATH`, exactly as `cargo install` always requires).

### Option 2: build from a local clone (for contributors, or if you want to inspect the source)

```sh
git clone https://github.com/shariful-islam-raiyan/Omni-Forge.git
cd Omni-Forge
cargo install --path crates/omni-cli
```

Functionally identical to Option 1 — this is exactly what was verified
locally before this was documented (see above); Option 1 just skips the
manual `git clone` step.

### Option 3: run without installing (for trying it out once)

```sh
git clone https://github.com/shariful-islam-raiyan/Omni-Forge.git
cd Omni-Forge
cargo run -p omni-cli -- --version
cargo run -p omni-cli -- create my-project
```

### Prebuilt binaries (GitHub Releases)

**Not published yet — no tag has been pushed.** `cargo install --git`/
`--path` (above) remains the verified, working installation path today.
A release workflow (`.github/workflows/release.yml`) exists and builds +
checksums `rai`/`omni` for Windows/Linux/macOS-Apple-Silicon on a
`v*.*.*` tag push; its build/package/checksum steps were validated by
running them by hand against a real release build, but the workflow
itself has not yet run on GitHub's infrastructure and no release has
been tagged. See [docs/installation.md](docs/installation.md) for the
checksum-verification commands to use once one exists.

### Migrating from `omni`

Every one of the install options above now produces **two** binaries:
`rai` (the primary command — use this) and `omni` (a deprecated
compatibility shim with identical behavior, which prints a one-line
deprecation warning to stderr before running). Nothing breaks if you
still type `omni build web` out of habit — it's the same code path as
`rai build web`. New documentation, templates, and CI examples all teach
`rai`. See [docs/migration-omni-to-rai.md](docs/migration-omni-to-rai.md)
for the full command mapping and why the rename happened.

## Requirements and prerequisites

- **Rust, stable** (see [`rust-toolchain.toml`](rust-toolchain.toml)) and
  Cargo — always required, for every target.
- **For the `backend` target, one of**: a Python 3 interpreter reachable
  as `python3`, `python`, or (on Windows) the `py` launcher (for
  components using `python-backend`), or a Node.js interpreter reachable
  as `node` (or, on Debian/Ubuntu, `nodejs`) (for components using
  `node-backend`) — a project only needs the one its components actually
  declare. The `web` target needs nothing beyond Rust — `web-static`
  renders in-process. Run `rai doctor` after installing to check what's
  actually available on your machine.
- **For contributing, or the optional real-browser test suite only**:
  Node.js 18+ — see [integration-tests/browser/README.md](integration-tests/browser/README.md).
  Not needed to install or use the CLI itself.
- **For the `android` target only**: a real Android SDK (at least one
  platform + build-tools), a JDK, and a Gradle distribution discoverable
  on this machine (see [ADR 0011](docs/decisions/0011-android-gradle-adapter.md)
  for exactly how each is found — typically all three already exist if
  Android Studio is installed). Run `rai doctor` to check.

## Quick start

```sh
rai create hello-world
cd hello-world
rai check
rai build web
rai dev             # serves every enabled target; prints each one's URL; Ctrl-C to stop
```

Several complete, ready-made examples ship in this repository — see
[docs/getting-started.md](docs/getting-started.md) for a full guided
walkthrough of the first four:

- [`examples/hello-web`](examples/hello-web) — the in-process
  `web-static` adapter.
- [`examples/hello-backend`](examples/hello-backend) — the out-of-process
  `python-backend` adapter; `rai build backend` there really spawns
  Python and runs a real script.
- [`examples/hello-node`](examples/hello-node) — the out-of-process
  `node-backend` adapter; same shape as `hello-backend`, a real Node.js
  interpreter instead — see [Node.js backend walkthrough](#nodejs-backend-walkthrough)
  above.
- [`examples/hello-fullstack`](examples/hello-fullstack) — web + Python
  backend at once, talking to each other over a declared, validated
  contract; see [Full-stack walkthrough](#full-stack-walkthrough-web--python-backend)
  below.
- [`examples/navbar-demo`](examples/navbar-demo) — component
  composition: a `ui.page` component embeds a separately-authored,
  reusable `ui.navbar` component's rendered output via `composes` — see
  [ADR 0010](docs/decisions/0010-component-composition-via-slots.md).
- [`examples/component-contracts-demo`](examples/component-contracts-demo)
  — a `ui.badge` component's declared output flows into a sibling
  `ui.caption` component's input via `${badge.shown_label}`, and a
  `ui.button` component's declared `click` event comes out as a real
  `data-omni-event="click"` attribute — see
  [ADR 0018](docs/decisions/0018-component-outputs-and-events.md).
- [`examples/hello-android`](examples/hello-android) — the `android-gradle`
  adapter; `rai build android` really invokes Gradle — see
  [Android walkthrough](#android-walkthrough-a-real-built-apk) below.

## CLI command reference

| Command | What it does |
|---|---|
| `rai --version` | Prints the installed CLI version. |
| `rai create <name> [--author <name>]` | Scaffolds a new project from the embedded `templates/basic`: `omni.yaml`, a working `web` target and component, a project-specific `README.md`, a default MIT `LICENSE`, and version-provenance files `omniforge.lock`/`PROJECT_INFO.md` recording the exact OmniForge version and version code that created it. Credits OmniForge/its creator in `omni.yaml`'s `framework:` block and leaves a separate, user-editable `metadata:` block (set via `--author`) for your own author/description/license. Refuses to touch a non-empty directory. (Web-target scaffolding only today.) |
| `rai check [--target <t>] [--json]` | Validates `omni.yaml`, discovers and validates components, and resolves each enabled (or specified) target without writing build output. For `backend`, this really spawns the Python adapter process in validate mode. |
| `rai adapter list [--json]` | Lists adapters compiled into this CLI, their protocol (`in-process/v1` or `out-of-process/v1`), declared capabilities, and toolchain requirements. |
| `rai adapter validate <path> [--json]` | Validates a third-party or in-progress adapter manifest on its own (schema + conformance) — accepts a directory or a direct `adapter.yaml` path. Does not register, load, or execute it. |
| `rai doctor` | Checks the local Rust toolchain and each adapter's declared external tool requirements — actually invokes them (trying every known alias, e.g. `python3`/`python`/`py`), never assumes. |
| `rai build <target\|all> [--allow-partial]` | Builds one target or every enabled target. Writes `dist/<target>/...` and `dist/build-report.json`. Fails (exit 1) if any enabled target has no available adapter, unless `--allow-partial` is passed. |
| `rai dev [targets...] [--port NAME=PORT]` | Builds and serves every enabled target (or just the ones named) at once. `web`-like targets get a built-in static HTTP server; a target whose adapter declares dev-serve support (today: `backend`) gets a real, supervised, long-lived child process with graceful-then-hard-kill shutdown on Ctrl-C. Ports auto-pick free unless pinned via `omni.yaml` or `--port`. See [docs/dev-workflow.md](docs/dev-workflow.md). |
| `rai test [targets...] [--json] [--timeout-secs <n>]` | Runs a real test command per target: an explicit `test.targets.<name>` command from `omni.yaml`, or a documented, adapter-specific convention (`cargo test`, `go test ./...`, `npm test`, `pytest`/`unittest discover`) detected only when its real marker file is present. Writes `dist/test-report.json`. Honestly reports `notestsfound` rather than faking a pass when neither applies. See [docs/testing.md](docs/testing.md). |
| `rai package <target\|all>` | Archives an already-built target's `dist/<target>/` into `dist/<target>.zip`. Run `rai build <target>` first — packaging and building are separate, explicit steps. Generic across every target; not adapter-specific. |
| `rai clean` | Removes the project's build output directory, after verifying it resolves strictly inside the project root. |
| `rai seo check <target> [--json]` | Real technical-SEO checks against an already-built target's `index.html` (title, description, viewport, canonical, single `<h1>`, image `alt` text, indexability). Exits non-zero on any failure — usable as a CI gate. See [docs/seo.md](docs/seo.md). |
| `rai seo report <target> [--json]` | Same checks as `seo check`, always exits 0 — informational only. |
| `rai game init\|validate\|engines\|doctor\|dev\|build\|export\|test\|info\|assets\|templates` | Game-engine orchestration (Godot/Unreal/Bevy/Unity) — a separate CLI surface from `rai build <target>` above, since a real engine project isn't decomposed into OmniForge components. `init` scaffolds a minimal real Godot project; `validate`/`info`/`assets`/`engines`/`templates` need no engine binary; `build <android\|windows>`/`export`/`dev`/`test` need the configured engine actually installed, and report `BLOCKED` honestly (never a fake success) when it isn't. Full per-command reference, the per-engine capability matrix, and exit codes: [docs/cli-reference.md](docs/cli-reference.md#rai-game-initvalidateenginesdoctordevbuildexporttestinfoassetstemplates). |
| `rai project info\|version\|doctor\|upgrade` | Inspects/maintains a project's `omniforge.lock` version provenance — distinct from the environment-focused `rai doctor` above. `info`/`version` report the OmniForge version a project was created with vs. the version installed now; `doctor` exits non-zero only on a genuine incompatibility (the project's schema is newer than this CLI understands); `upgrade` safely back-fills a missing lock file for a project that predates this feature, never overwriting an existing one. See [docs/cli-reference.md](docs/cli-reference.md#rai-project-infoversiondoctorupgrade). |

All commands return a non-zero exit code on failure and print structured,
stable-coded diagnostics (e.g. `E-RESOLVE-NO-IMPLEMENTATION`,
`E-ADAPTER-TOOLCHAIN-MISSING`) to stderr — see
[docs/troubleshooting.md](docs/troubleshooting.md) for the full table.
See [docs/cli-reference.md](docs/cli-reference.md) for the detailed,
per-command reference (every flag, what each writes to disk, exact exit
semantics).

## Example walkthrough: a static site

```sh
cd examples/hello-web
rai check                 # validate without building
rai build web              # writes dist/web/
rai dev web                 # serves it; prints READY web http://127.0.0.1:<port>
```

Open the printed URL: a real page with an `<h1>` from `web/app.yaml`, a
message from the component's default input, and `public/style.css`
applied. Press Ctrl-C to stop. `rai clean` removes `dist/`.

## Node.js backend walkthrough

```sh
cd examples/hello-node
rai check                 # validate without building
rai build backend          # writes dist/backend/, really invokes node
cat dist/backend/output.txt  # real captured output from the real script
```

`examples/hello-node` is structurally identical to `examples/hello-backend`
— same `omni.yaml` shape, same `svc.greeter` component, same
`backend/service.json` entry file — but its component declares
`implementations.backend.adapter: node-backend` and its source is
`service.js` instead of `service.py`. Requires a Node.js interpreter on
`PATH` (`node`, or `nodejs` on Debian/Ubuntu); `rai doctor` reports
exactly what's missing if it isn't found. See
[ADR 0012](docs/decisions/0012-node-backend-adapter.md).

## Full-stack walkthrough: web + Python backend

```sh
cd examples/hello-fullstack
rai dev
```

You'll see each target build, then a `READY <target> http://127.0.0.1:<port>`
line as it starts serving — `backend` first (a real, supervised Python
HTTP server process), then `web` (a static page whose `api_base` is baked
in at build time to match `backend`'s configured port). Open the `web`
URL: the page's own JavaScript fetches from the real backend and renders
its response — not a simulated call. Press Ctrl-C: `rai dev` stops the
backend process (a graceful signal first, a hard kill only if that
doesn't work within its grace period) and the static server, printing
what happened to each before exiting.

This example is the project's main proof point: one `omni.yaml`, two
targets, one declared API contract
(`examples/hello-fullstack/backend/api-contract.json`), checked for real
at three levels — HTTP (`crates/omni-cli/tests/fullstack_http.rs`),
process lifecycle (`crates/omni-cli/tests/dev_lifecycle.rs`), and a real
browser (`integration-tests/browser/`). See
[examples/hello-fullstack/README.md](examples/hello-fullstack/README.md)
for exactly what's automated vs. what that's still manual.

## Android walkthrough: a real, built APK

```sh
cd examples/hello-android
rai doctor          # shows exactly which SDK/JDK/Gradle will be used
rai build android    # genuinely invokes Gradle; writes dist/android/app-debug.apk
```

`dist/android/app-debug.apk` is a real, debug-signed Android package —
inspect it with `unzip -l` or Android's own `aapt2 dump badging` to see
its real package name, app label, and SDK versions. Requires a real
local Android SDK/JDK/Gradle (see
[Requirements and prerequisites](#requirements-and-prerequisites) and
[ADR 0011](docs/decisions/0011-android-gradle-adapter.md)); `rai doctor`
reports exactly what's missing if the build can't run. See
[examples/hello-android/README.md](examples/hello-android/README.md) for
exactly what's verified vs. not (no emulator/device install, no release
signing, no `.aab`).

## Game development: a real, multi-engine game-development ecosystem

OmniForge orchestrates real game engines — **it is not a replacement
for Godot, Unreal, Unity, or Bevy**, and does not render, simulate
physics, or play audio itself. Four engine adapters exist today, each
honestly scoped to what's actually verifiable:

| Engine | Status |
|---|---|
| **Bevy** | **Real, verified end to end** — `examples/bevy-2d-platformer` and `examples/bevy-3d-thirdperson` were genuinely built (`cargo build`) and launched this session, with zero new installs (Bevy is a Rust crate) |
| **Godot** | Real adapter, engine execution Blocked — not installed on this development machine |
| **Unity** | Detected (6000.5.7f1 found via Unity Hub) but Blocked — no activated license, no Android module |
| **Unreal** | Detection/`.uproject`-validation only — needs an Epic account + 30–100GB |

```sh
cd examples/bevy-2d-platformer    # the one that's genuinely verified today
rai game validate
rai game build windows             # real cargo build + real artifact verification
./dist/game/windows/bevy-2d-platformer-debug.exe

cd ../open-world-android           # the GTA-inspired flagship (Godot, Blocked)
rai game validate
rai game engines                   # lists every compiled-in engine's real detection status
```

`examples/open-world-android` is an original, GTA-inspired (not GTA —
no copyrighted characters, maps, or assets) vertical slice: a small
procedural city district, a third-person player, one drivable vehicle
with real wheel physics, a few NPCs, one "package run" mission, and a
procedurally-built mobile touch HUD, using zero external/downloaded
assets by design. **Godot is not installed on this project's own
development machine**, so the real engine has never opened or run this
content — see [`OMNIFORGE_GAME_ECOSYSTEM_STATUS.md`](OMNIFORGE_GAME_ECOSYSTEM_STATUS.md)
for the exact, current, itemized verification status of every piece.

Full documentation: [docs/game-development/README.md](docs/game-development/README.md)
(start here), [docs/game-types/](docs/game-types/) (20 genre guides,
including the deep [GTA-style open-world guide](docs/game-types/gta-style-open-world.md)),
and [docs/game-systems/](docs/game-systems/) (20 reusable-system
guides, each honest about implemented vs. planned).

## Adapter architecture and extension guide

An adapter connects OmniForge to one real toolchain, through one Rust
trait (`Adapter`: `manifest`/`validate`/`compile`, plus an optional
`dev_serve_plan`) implemented one of three ways — **in-process**
(`web-static`, compiled directly into `rai`), **out-of-process**
(`python-backend`/`node-backend`/`typescript-backend`/`go-backend`/
`rust-backend`/`java-backend`, a separate process speaking a versioned
JSON wire protocol via the generic, language-neutral `ProcessAdapter`),
or **in-process, safely shelling out to a real external build tool**
(`android-gradle`/`windows-desktop`, via
`omni_adapter_api::process::run_tool`).

Adding a new adapter means writing a schema-validated `adapter.yaml`,
implementing `validate`/`compile`, passing the conformance checker, and
registering it in `crates/omni-cli/src/registry.rs` — there is no
third-party/dynamic loading yet, by design (see
[docs/security-model.md](docs/security-model.md)). Full, step-by-step
guides with real source references: **[docs/ADDING_AN_ADAPTER.md](docs/ADDING_AN_ADAPTER.md)**
(the general contract), **[docs/ADDING_A_LANGUAGE.md](docs/ADDING_A_LANGUAGE.md)**,
**[docs/ADDING_A_PLATFORM.md](docs/ADDING_A_PLATFORM.md)**, and the
full trait/wire-protocol reference at
**[docs/ADAPTER_API_REFERENCE.md](docs/ADAPTER_API_REFERENCE.md)**.
There is currently no separate "Adapter SDK" crate beyond
`omni-adapter-api` itself — tracked in [ROADMAP.md](ROADMAP.md#7-developer-experience),
not claimed to exist today.

## Components and the API contract format

A **component** (`component.yaml`) declares a name, kind (`ui`,
`service`, `logic`, `library`, `tool`), a typed interface (inputs,
defaults, required-ness), and one implementation per target it supports.
The resolver checks every adapter capability (target, kind, operation)
*before* ever calling into an adapter — an adapter is never invoked for
something it didn't declare support for. A component may also declare
`composes`: named slots whose value is another component's fully
rendered, already-escaped output, letting components like a navbar or
footer be written once and embedded inside others — see
[ADR 0010](docs/decisions/0010-component-composition-via-slots.md) and
[`examples/navbar-demo`](examples/navbar-demo). A component may also
declare `outputs` (a single `{{input_name}}` relabeling of one of its own
inputs) and `events` (emitted as a real `data-omni-event="name"`
attribute wherever a template writes `{{on:name}}`); a composed sibling
slot's `inputs` may consume another slot's output via `${slot.output}` —
see [ADR 0018](docs/decisions/0018-component-outputs-and-events.md) and
[`examples/component-contracts-demo`](examples/component-contracts-demo).

An **API contract** (`api-contract.json`) is a small, custom,
OpenAPI-*inspired* document — paths, HTTP methods, request/response
bodies as inline JSON Schema (draft-07) fragments, and per-status-code
responses. It is **not** an OpenAPI document (see
[Explicitly unsupported / planned](#explicitly-unsupported--planned)).
A target can declare `contract: path/to/api-contract.json` in
`omni.yaml`; when it does, `rai build`/`rai check` schema-validate that
file as part of building the target, and its bytes become part of the
build's cache key. The library also exposes reusable validators
(`ApiOperation::validate_request_body`, `ApiResponse::validate_body`) so
a real HTTP response or request body can be checked against the declared
schema — used by `crates/omni-cli/tests/fullstack_http.rs` against a
real running backend. See [docs/api-contract-format.md](docs/api-contract-format.md),
[docs/component-specification.md](docs/component-specification.md), and
[ADR 0008](docs/decisions/0008-api-contract-is-a-custom-format.md).

## Building, developing, testing, and cleaning

```sh
rai build web                 # one target
rai build all                 # every enabled target, independently
rai build all --allow-partial # accept a target with no available adapter
rai dev                       # build + serve every enabled target, managed lifecycle
rai dev web backend --port web=5173 --port backend=9000
rai test                      # explicit test.* config, or a real convention (cargo test/go test/npm test/pytest); honest "no tests found" otherwise
rai package web                # dist/web.zip, from an already-built target
rai clean                     # remove dist/, safely scoped to the project root
```

See [docs/dev-workflow.md](docs/dev-workflow.md) for port configuration,
what actually runs during `rai dev`, and the distinction between
development and production behavior.

### Testing this repository (for contributors)

```sh
cargo build --workspace
cargo test --workspace      # 208 tests: unit + integration + adapter conformance + dev-process lifecycle + composition + component outputs/events + node-backend + typescript-backend + go-backend + rust-backend + windows-desktop + parallel-build + seo + adapter-validate + android-gradle (real Gradle build skipped unless OMNIFORGE_RUN_ANDROID_E2E=1 — see ADR 0011)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
bash scripts/verify.sh      # all of the above, plus end-to-end builds of all three examples
```

A separate, additional, real-browser suite (Playwright/Chromium, requires
Node.js) lives in `integration-tests/browser/` — see
[its README](integration-tests/browser/README.md). It is **not** run by
`cargo test`/`scripts/verify.sh`:

```sh
cd integration-tests/browser
npm install
npx playwright install chromium
npm test
```

## Troubleshooting

Every error prints a stable code (`E-...`) and, usually, a suggestion.
`rai check`/`rai doctor` catch most configuration and toolchain
problems before a build. The full table of documented codes and fixes is
[docs/troubleshooting.md](docs/troubleshooting.md).

## Contributing

Issues and pull requests are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md)
for development setup, project ground rules (the core must stay
language-neutral; a feature isn't "Implemented" without a passing test;
new adapters must pass the conformance suite), and commit/PR expectations.
Please read [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), and report security
issues per [SECURITY.md](SECURITY.md) rather than as a public issue.

## Roadmap

See [ROADMAP.md](ROADMAP.md) for the high-level direction and
[docs/roadmap.md](docs/roadmap.md) for the full, detailed,
continuously-updated Implemented/Partial/Planned/Blocked breakdown that
backs every status claim in this README. For versioning policy and how
to upgrade, see [docs/versioning.md](docs/versioning.md) and
[docs/upgrading.md](docs/upgrading.md).

## License

MIT — see [LICENSE](LICENSE). This license covers the OmniForge
framework itself; a project you create with `rai create` gets its own
separate `LICENSE` file (MIT by default, independent and yours to
change).

## Acknowledgements

Created and maintained by [Shariful Islam Raiyan](https://github.com/shariful-islam-raiyan).

OmniForge is built on top of (and grateful to) the broader Rust and
open-source ecosystem it depends on directly, including
[Cargo](https://doc.rust-lang.org/cargo/)/[Clap](https://docs.rs/clap)
(CLI parsing), [serde](https://serde.rs)/[serde_yaml](https://docs.rs/serde_yaml)
(configuration), [jsonschema](https://docs.rs/jsonschema) (schema
validation), [ctrlc](https://docs.rs/ctrlc) (cross-platform shutdown
signaling), and [Playwright](https://playwright.dev) (real-browser
testing). See `Cargo.lock` for the complete, exact dependency list.
