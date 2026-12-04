# Repository map

A directory-by-directory guide to this repository, for a developer
oriented by file location rather than by narrative. For *how the
pieces relate at runtime*, see
[ARCHITECTURE_DEEP_DIVE.md](ARCHITECTURE_DEEP_DIVE.md) — this document
is about *where things live*, that one is about *how they work*.

```
Omni-Forge/
├── Cargo.toml              Workspace root -- [workspace.package].version
│                           is the SINGLE source of truth for the
│                           framework version (crates/omni-core/src/
│                           version.rs reads it via env!()).
├── Cargo.lock              Committed -- pinned dependency versions,
│                           scanned by the dependency-audit CI job.
├── rust-toolchain.toml     The pinned stable Rust toolchain.
├── specs/                  Every versioned JSON Schema OmniForge reads
│                           or writes. See SCHEMA_AND_CONFIGURATION_GUIDE.md.
├── crates/                 The Rust workspace members -- see below.
├── adapters/                Non-Rust adapter *implementations* (the
│                           actual Python/Node/TypeScript/Go/Rust/Java
│                           scripts the out-of-process adapters embed
│                           and spawn) plus every adapter's adapter.yaml
│                           manifest, in-process and tool-shelling alike.
├── templates/basic/         What `rai create` scaffolds, embedded into
│                           the binary at compile time.
├── examples/                Complete, buildable example projects -- see
│                           EXAMPLES.md for the full catalog.
├── fixtures/                 Static valid/invalid omni.yaml fixtures used
│                           by crates/omni-core's own tests.
├── integration-tests/browser/ The real-browser (Playwright) E2E suite --
│                           additive, Node-based, outside `cargo test`.
├── scripts/verify.sh        fmt + clippy + tests + end-to-end example
│                           builds, in one command -- what CI's `test`
│                           job and a contributor's pre-PR check both run.
├── docs/                     Every document described in the sections
│                           below.
├── .github/workflows/       ci.yml (test/android/dependency-audit jobs)
│                           and release.yml (tag-triggered release
│                           build/package/publish) -- see
│                           RELEASE_PROCESS.md.
└── <root>*.md               README.md (the front door), CONTRIBUTING.md,
                            CODE_OF_CONDUCT.md, SECURITY.md, SUPPORT.md,
                            CHANGELOG.md, ROADMAP.md (short, canonical
                            pointer), and several OMNIFORGE_*.md
                            historical session reports (see "Historical
                            status documents" below -- read with
                            suspicion, not as current truth).
```

## The Rust workspace (`crates/`)

| Crate | Responsibility |
|---|---|
| `omni-core` | The language-neutral project model: `omni.yaml` loading/validation, component discovery, the dependency graph/resolver, the local build cache, path-safety primitives, diagnostics, and the version-provenance types (`version.rs`, `spec/project_lock.rs`). **Never parses a target language.** |
| `omni-adapter-api` | The `Adapter` trait every adapter implements; the out-of-process execution engine (`process.rs`: safe spawning, controlled env, enforced timeout); the long-lived dev-server process manager (`devserver.rs`); the adapter conformance checker (`conformance.rs`); the wire-protocol types (see `docs/adapter-protocol.md`). |
| `omni-web-adapter` | The `web-static` adapter: in-process `{{field}}` template rendering, asset copying, build-manifest generation, component composition/outputs/events, SEO head/robots.txt/sitemap generation. |
| `omni-android-adapter` | The `android-gradle` adapter: Android SDK/JDK/Gradle toolchain discovery, Gradle project generation, Kotlin templating, real Gradle invocation, APK verification. |
| `omni-windows-adapter` | The `windows-desktop` adapter: Rust-source templating, real `rustc` invocation, execution of the compiled native binary. |
| `omni-cli` | The `rai` (and deprecated `omni`) binaries, plus a `lib` target for white-box adapter tests: command wiring (`src/commands/`), the build orchestrator, the unified dev-process runtime, the Python/Node/TypeScript/Go/Rust/Java backend adapters' Rust-side wiring, and the `registry.rs` list of every compiled-in adapter. |
| `omni-game-api` | The `GameEngineAdapter` contract (a deliberately separate trait from `Adapter`) every game-engine adapter implements; shared artifact-verification helpers. |
| `omni-godot-adapter` | The real Godot adapter: toolchain discovery + real `godot` CLI invocation via `process::run_tool`. |
| `omni-unreal-adapter` | Real installation/`.uproject`/UAT discovery; every build-affecting operation reports `BLOCKED` (no Unreal install in the reference environment). |
| `omni-bevy-adapter` | The only game-engine adapter verified end to end — drives real `cargo check`/`build`/`test` against a Bevy project (a normal Rust crate). |
| `omni-unity-adapter` | Detection, installed-module inventory, and license-file detection; every build-affecting operation reports `BLOCKED` (no activated license/Android module in the reference environment). |

## `docs/` — full inventory by purpose

**Front door and decision-making** — `why-omniforge.md`, `COMPARISON.md`,
`WHEN_TO_USE_OMNIFORGE.md`, `BENEFITS.md`: whether and why to use
OmniForge at all, compared fairly against other tools.

**Getting started** — `getting-started.md`, `installation.md`,
`project-structure.md`, `project-format.md`, `migration-omni-to-rai.md`.

**Tutorials** — `tutorials/` (40 numbered files + `README.md` index +
`LEARNING_PATHS.md`): hands-on, step-by-step lessons. See
[`tutorials/README.md`](tutorials/README.md).

**Reference** — `cli-reference.md` (every `rai` subcommand),
`component-specification.md`, `api-contract-format.md`,
`adapter-protocol.md`, `security-model.md`, `resolver.md`,
`build-system.md`, `caching.md`, `dev-workflow.md`, `seo.md`,
`testing.md`, `troubleshooting.md`.

**Architecture** — `architecture.md` (the overview),
`ARCHITECTURE_DEEP_DIVE.md` (the detailed companion),
`ADAPTER_API_REFERENCE.md`, `BUILD_PIPELINE_GUIDE.md`,
`SCHEMA_AND_CONFIGURATION_GUIDE.md`, `decisions/` (20 numbered ADRs —
the real rationale behind every non-obvious design choice).

**Developer and maintainer handbook** — `DEVELOPER_GUIDE.md`,
`DEVELOPMENT_SETUP.md`, `TESTING_GUIDE.md`, `DEBUGGING_GUIDE.md`,
`CONTRIBUTION_WORKFLOW.md`, `MAINTAINERS_GUIDE.md`,
`MAINTENANCE_PLAYBOOK.md`, `NEW_MAINTAINER_HANDOFF.md`, this file.

**Extension guides** — `ADDING_A_LANGUAGE.md`, `ADDING_AN_ADAPTER.md`,
`ADDING_A_PLATFORM.md`, `ADDING_A_GAME_ENGINE.md`,
`ADDING_A_CLI_COMMAND.md`, `ADDING_A_CORE_FEATURE.md`,
`TESTING_NEW_INTEGRATIONS.md`.

**Versioning, compatibility, releases** — `versioning.md` (the policy),
`COMPATIBILITY.md` (the version-axis matrix), `upgrading.md` (the
practical checklist), `MIGRATIONS.md` (the future migration-engine
contract), `RELEASE_PROCESS.md`, `RELEASE_CHECKLIST.md`.

**Contributor ecosystem** — `FIRST_CONTRIBUTION.md`,
`ISSUE_REPORTING.md`, `PULL_REQUEST_GUIDE.md`, `PROJECT_GOVERNANCE.md`
(plus the root `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`,
`SUPPORT.md`).

**Game development** — `game-development/` (9 master files, start at
`game-development/README.md`), `game-types/` (20 genre guides),
`game-systems/` (20 reusable-system guides).

**Project tracking** — `roadmap.md` (the detailed, item-by-item
Implemented/Partial/Planned/Blocked matrix — the source of truth the
root `ROADMAP.md` summarizes), `EXAMPLES.md` (the example catalog).

## Historical status documents (root-level, not living docs)

`OMNIFORGE_CURRENT_STATUS.md`, `OMNIFORGE_DEVELOPMENT_PROGRESS.md`,
`OMNIFORGE_FINAL_COMPLETION_PLAN.md`,
`OMNIFORGE_FINAL_COMPLETION_REPORT.md`,
`OMNIFORGE_GAME_DEVELOPMENT_PLAN.md`,
`OMNIFORGE_GAME_DEVELOPMENT_REPORT.md`,
`OMNIFORGE_GAME_ECOSYSTEM_PLAN.md`,
`OMNIFORGE_GAME_ECOSYSTEM_STATUS.md`,
`OMNIFORGE_NEXT_RELEASE_REPORT.md`, `IMPLEMENTATION_STATUS.md`,
`IMPLEMENTATION_PROGRESS.md`, `IMPLEMENTATION_VERIFICATION.md`, and
`IMPLEMENTATION_BLOCKERS.md` are dated, session-scoped self-reports from
earlier work on this project. They are **not deleted** (this project's
convention is to preserve history rather than rewrite it), but they are
**not kept in sync** with the current codebase either. Treat
`OMNIFORGE_REPOSITORY_AUDIT.md` and
`OMNIFORGE_MASTER_DOCUMENTATION_PROGRESS.md` (both dated and
continuously updated) as the current record, and everything listed in
this paragraph as historical context only — if one of them disagrees
with the current source code or with `docs/roadmap.md`, the code and
`docs/roadmap.md` win.

## How to find things fast

- **"What does `rai <command>` actually do?"** → `docs/cli-reference.md`
  (this is mechanically checked against the real `clap` command tree by
  `crates/omni-cli/tests/doc_coverage.rs` — it cannot silently drift).
- **"Why was it built this way?"** → `docs/decisions/` (ADRs), numbered
  and never rewritten after acceptance.
- **"Is this feature actually real?"** → `docs/roadmap.md`'s status
  table, backed by a file and a test for every row.
- **"How do I add X?"** → the matching `docs/ADDING_A_*.md` guide.
- **"Where's the schema for Y?"** → `docs/SCHEMA_AND_CONFIGURATION_GUIDE.md`.
