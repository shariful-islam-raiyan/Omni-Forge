# OmniForge Repository Audit

**Audit date**: 2026-12-03. **Scope**: a fresh, independent re-check of
the repository against the 20-phase "ultimate master documentation"
request, not a copy of any prior self-report. Where this audit
disagrees with an older root-level status doc, this one wins — see
"Superseded status docs" at the end.

This document distinguishes four things that are easy to conflate:
**documentation existing**, **code implemented**, **tests passing**,
and **a real toolchain/build artifact verified**. A feature is only
called "implemented" here if real code backs it; it is only called
"verified" if a real external toolchain (Godot, Gradle, a browser, a
Rust/Python/Node/Go/Java compiler) actually ran and produced a real
artifact.

## 1. What OmniForge currently is (verified)

A Rust workspace (`[workspace.package] version = "0.2.0"` in the root
`Cargo.toml` — the single source of truth for the framework version, no
duplication found anywhere) implementing:

- **`omni-core`**: the language-neutral project model — `omni.yaml`
  loading/validation (`specs/project.schema.json`), a component graph
  resolver, a build-report/test-report spec, and (new this session) a
  version-provenance spec (`specs/project-lock.schema.json`).
- **`omni-cli`** (binary `rai`, deprecated alias `omni`): the orchestrating
  CLI — `create`, `check`, `adapter list/validate`, `doctor`, `build`,
  `dev`, `test`, `package`, `clean`, `seo check/report`, `game
  init/validate/engines/doctor/dev/build/export/test/info/assets/
  templates`, and (new) `project info/version/doctor/upgrade`.
- **Adapters** (each its own crate): `omni-web-adapter` (static site,
  real, CI-verified), `omni-android-adapter` (real Gradle→APK, CI-gated
  E2E job), `omni-windows-adapter` (real Win32/console Rust build),
  `omni-godot-adapter` (real toolchain discovery + CLI invocation —
  Godot itself is not installed in this environment, so the full export
  path is exercised only via its honest `BLOCKED` path, not a real
  engine run), `omni-unreal-adapter` (detection/design-only — no `tests/`
  dir, every build-affecting op reports `BLOCKED`, Unreal is not
  installed here), `omni-bevy-adapter` and `omni-unity-adapter`
  (detection-only, no real build verification).
- Backend-language orchestration (Python/Node/TypeScript/Go/Java/Rust)
  lives inside `omni-cli`'s own adapter registry, each exercised in CI
  against the real toolchain across ubuntu/windows/macos, asserting real
  output files — this is the most thoroughly cross-platform-verified
  part of the system.

OmniForge is **not** a web framework, a game engine, or tied to any one
target language — it is a project-manifest-driven orchestrator that
calls out to adapters, each of which may itself wrap a real
language toolchain or engine. Its own implementation happens to be
Rust; that is an implementation detail, not an architectural claim
about what it can orchestrate.

## 2. This session's change: version provenance + creator branding (Phases 7–8)

Implemented, tested, and verified end-to-end (not just documented):

- `omni_core::version` — `FRAMEWORK_VERSION` (from `CARGO_PKG_VERSION`)
  and `framework_version_code()` (`MAJOR*1_000_000 + MINOR*1_000 +
  PATCH`, derived from Cargo's own per-crate env vars, never a second
  hardcoded literal).
- `omni_core::spec::ProjectLock` + `specs/project-lock.schema.json`
  (schema `omniforge.dev/project-lock/v1`, registered in `schema.rs`
  exactly like every other spec document) — `framework`, `cli`,
  `framework_version`, `framework_version_code`, `project_schema_version`,
  `created_at`, a locally-unique `project_id` (SHA-256 of name + timestamp
  + PID + an in-process counter, truncated to 16 hex chars — deliberately
  *not* a UUID dependency), `project_name`, `project_author`.
- `rai create <name> [--author <name>]` now writes `omniforge.lock`
  (JSON) and `PROJECT_INFO.md` (human-readable) alongside the existing
  `omni.yaml`/`README.md`/`LICENSE`. `--author` sets the *project's own*
  author (`omni.yaml`'s `metadata.author`) — separate from, and never
  overriding, the pre-existing `project.framework.creator: Shariful
  Islam Raiyan` block (which already existed before this session, just
  wasn't stamped into a dedicated provenance file).
- `rai project info|version|doctor|upgrade` — new subcommand family,
  distinct from the pre-existing, environment-focused `rai doctor`.
  `doctor` fails (exit 1) only on a genuine incompatibility — a lock
  file whose `project_schema_version` is newer than this CLI
  understands — never on a merely-missing lock file (a legacy project).
  `upgrade` back-fills a missing lock honestly (stamped with today's
  date, explicitly not claiming to know the real original creation
  time) and is a safe no-op if a compatible lock already exists; it
  never overwrites an existing file.

**Verified**: 17 new tests (`omni-core`: version-code derivation,
`ProjectLock` construction/round-trip/compatibility, schema validation,
loader read/write round-trips, corrupt-JSON/unknown-schema-tag
rejection; `omni-cli`: the full create→info/version/doctor/upgrade flow,
`--author` propagation, the legacy-no-lock path, and a forced
future-schema-version failure), all passing alongside the full
pre-existing workspace suite (`cargo test --workspace --no-fail-fast`
reports 311 passing, 0 failed, this session, including the 17 new
ones — not compared against the prior session's "269" figure, since
that number's own counting method (which tests it included/excluded)
was not re-derived here; what matters is 0 failures, not the raw count),
`cargo fmt --check`, and `cargo clippy --workspace --all-targets -- -D
warnings`. Manually smoke-tested against the real `rai.exe` binary
(not just `cargo test`) for the create → info → doctor → delete-lock →
upgrade → re-upgrade-is-a-noop sequence.

**Not done in this pass** (explicitly out of scope, not silently
dropped): no `rai self-update` (the project already documents, in
`docs/versioning.md`, a deliberate decision not to build one until a
real checksummed release pipeline exists — this audit found no reason
to revisit that); no schema migration *logic* beyond "detect and refuse
a too-new schema" (`project_schema_version` is still `1` everywhere — there is
nothing to migrate between yet, so a migration engine would be
speculative code with no real schema change to exercise it against).

## 3. Gaps found, by phase (not yet done)

| Phase | Deliverable | Status |
|---|---|---|
| 2 | `docs/ABOUT.md`, `docs/CORE_CONCEPTS.md`, `docs/CAPABILITIES.md`, `docs/LIMITATIONS.md` | Missing. `docs/why-omniforge.md` and `docs/architecture.md` (lowercase, pre-existing) cover *some* of this ground already — any new file should cross-link rather than duplicate. |
| 4 | `docs/COMPARISON.md`, `docs/WHEN_TO_USE_OMNIFORGE.md` | **Done** (later session, 2026-12-04) — both written from a fresh re-inspection of the current source/adapters/examples, cross-linked with `docs/why-omniforge.md` rather than duplicating it. |
| 5 | `docs/tutorials/*` (~40 files requested) | Missing entirely — the single largest undone item in this request. Explicitly deferred again in the 2026-12-04 session pending a scoping discussion. |
| 6 | `docs/CLI_REFERENCE.md` | A lowercase `docs/cli-reference.md` already exists and is current (this session kept it in sync). Creating an uppercase duplicate would violate "no duplicate documentation" — recommend treating the existing file as the deliverable. |
| 9 | `docs/MIGRATIONS.md`, `docs/COMPATIBILITY.md`, `docs/RELEASE_PROCESS.md` | Missing. `docs/versioning.md`/`docs/upgrading.md` (pre-existing, updated this session) cover adjacent ground. |
| 11 | `docs/DEVELOPER_GUIDE.md`, `docs/MAINTAINERS_GUIDE.md`, `docs/DEVELOPMENT_SETUP.md`, `docs/TESTING_GUIDE.md`, `docs/ADDING_A_LANGUAGE.md`, `docs/ADDING_A_PLATFORM.md`, `docs/ADDING_AN_ADAPTER.md`, `docs/ADDING_A_FEATURE.md` | Missing. `CONTRIBUTING.md` (58 lines) exists but is thin relative to what's requested here. |
| 13 | `docs/BENEFITS.md` | **Done** (later session, 2026-12-04) — written with an explicit "costs and trade-offs" section alongside the benefits, per instruction not to produce one-sided marketing copy. |
| 16 | Documentation website (Docusaurus/VitePress/MkDocs/Starlight) | Not started; not evaluated in this session. |
| 12 | `OMNIFORGE_ROADMAP.md` (root) | Root `ROADMAP.md` already exists and is current; `docs/roadmap.md` is the detailed version. Creating a third, differently-named file would be the duplication this project's own conventions avoid. |

## 4. CLI commands not yet documented anywhere (pre-existing gap, not introduced this session)

`docs/cli-reference.md` and the root README's CLI table do not mention
`rai game *` (12 subcommands) at all, despite it being real, tested code
(`crates/omni-game-api`, `omni-godot-adapter`). This predates this
session and should be closed before claiming the CLI reference is
complete.

## 5. Superseded status docs

The repository root accumulated several self-reports across sessions.
Newest-wins, in order: `OMNIFORGE_GAME_ECOSYSTEM_STATUS.md` (dated
2026-12-03, HEAD `18f79c0` at the start of this session) is the most
current full audit; `OMNIFORGE_NEXT_RELEASE_REPORT.md` and
`OMNIFORGE_FINAL_COMPLETION_REPORT.md` are earlier in the same day's
chain; `OMNIFORGE_DEVELOPMENT_PROGRESS.md` self-declares "Superseded" at
its own top. `IMPLEMENTATION_STATUS.md`/`_PROGRESS.md`/`_VERIFICATION.md`/
`_BLOCKERS.md` are an older, separate chronological log family (test
counts as low as 146) effectively superseded by everything listed
above. None of these are rewritten or deleted by this audit — they are
left as historical record, per the instruction not to remove existing
material — but a reader should treat this document and
`OMNIFORGE_MASTER_DOCUMENTATION_PROGRESS.md` as current.

## 6. Environment constraints (unchanged from the most recent prior check)

Godot, Unreal Engine, and the Android NDK/`sdkmanager` are not installed
in this development environment (user declined installation when asked
directly in the prior session). Unity 6000.5.7f1 is installed but
unlicensed and without its Android module. These are real,
environment-level blockers on verifying Godot/Unity/Unreal build paths
further — not implementation gaps in the adapters' own code, which
already reports `BLOCKED` honestly rather than faking success.
