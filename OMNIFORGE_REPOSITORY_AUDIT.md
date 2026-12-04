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

## 3. Gaps found, by phase — updated 2026-12-04 (final handoff session)

Status as of the "final master completion mission" session (the one
that produced the 40-tutorial library, the full developer/maintainer
handbook, the extension guides, migration/versioning/release docs, the
contributor ecosystem docs, the roadmap consolidation, the example
catalog, and the documentation website):

| Phase | Deliverable | Status |
|---|---|---|
| 2 | `docs/ABOUT.md`, `docs/CORE_CONCEPTS.md`, `docs/CAPABILITIES.md`, `docs/LIMITATIONS.md` | Still not created under these exact names — `docs/why-omniforge.md`, `docs/architecture.md`, `docs/ARCHITECTURE_DEEP_DIVE.md`, and `docs/WHEN_TO_USE_OMNIFORGE.md` cover the same real ground under names that better fit this project's existing conventions. Treat this phase as substantially covered, not literally done under the originally-requested filenames. |
| 4 | `docs/COMPARISON.md`, `docs/WHEN_TO_USE_OMNIFORGE.md` | **Done** (2026-12-04 session). |
| 5 | `docs/tutorials/*` (~40 files requested) | **Done** (2026-12-04 final handoff session) — 40 tutorial files plus `docs/tutorials/README.md` (index) and `docs/tutorials/LEARNING_PATHS.md` (6 goal-oriented reading orders). Every command cross-checked against `docs/cli-reference.md`; every adapter/engine status note matches the real Implemented/Verified/Blocked vocabulary. |
| 6 | `docs/CLI_REFERENCE.md` | A lowercase `docs/cli-reference.md` already exists, is current, and is mechanically kept honest by `crates/omni-cli/tests/doc_coverage.rs`. No uppercase duplicate created. |
| 9 | `docs/MIGRATIONS.md`, `docs/COMPATIBILITY.md`, `docs/RELEASE_PROCESS.md` | **Done** (2026-12-04 session) — plus `docs/RELEASE_CHECKLIST.md` (not originally named but a natural companion) and an update to the existing `docs/versioning.md` (not a duplicate). |
| 11 | `docs/DEVELOPER_GUIDE.md`, `docs/MAINTAINERS_GUIDE.md`, `docs/DEVELOPMENT_SETUP.md`, `docs/TESTING_GUIDE.md`, `docs/ADDING_A_LANGUAGE.md`, `docs/ADDING_A_PLATFORM.md`, `docs/ADDING_AN_ADAPTER.md`, `docs/ADDING_A_FEATURE.md` | **Done** (2026-12-04 session), under `docs/ADDING_A_CORE_FEATURE.md` rather than the originally-named `ADDING_A_FEATURE.md` (clearer name, same intent) — plus `docs/DEBUGGING_GUIDE.md`, `docs/CONTRIBUTION_WORKFLOW.md`, `docs/ARCHITECTURE_DEEP_DIVE.md`, `docs/ADAPTER_API_REFERENCE.md`, `docs/BUILD_PIPELINE_GUIDE.md`, `docs/SCHEMA_AND_CONFIGURATION_GUIDE.md`, `docs/ADDING_A_GAME_ENGINE.md`, `docs/ADDING_A_CLI_COMMAND.md`, `docs/TESTING_NEW_INTEGRATIONS.md` beyond the original list. `CONTRIBUTING.md` was reviewed and extended (not rewritten) to link into this new handbook. |
| 13 | `docs/BENEFITS.md` | **Done** (2026-12-04 session). |
| 16 | Documentation website (Docusaurus/VitePress/MkDocs/Starlight) | **Done** (2026-12-04 final handoff session; link-fix pass same day) — MkDocs Material, chosen over the other three for the lowest-complexity setup that still met every stated requirement (search, syntax highlighting, copy buttons, responsive theme, dark/light mode). `mkdocs build --strict` passes with **zero warnings** (confirmed, not assumed): every link from `docs/*.md` to a root-level file (`README.md`, `CONTRIBUTING.md`, `SECURITY.md`, etc.) was rewritten to a real `github.com/.../blob\|tree/main/...` URL instead of a relative path MkDocs' `docs/`-scoped `docs_dir` can't serve as a page; a custom GitHub-compatible slugify (`mkdocs_slugify.py`) keeps heading anchors identical between GitHub's rendering and this site's; `crates/omni-cli/tests/doc_links.rs` was extended to validate those GitHub URLs against the real local repository (not just skip them as opaque external links) so a future edit that breaks one fails that test. 176 real HTML pages generated. A GitHub Actions workflow (`.github/workflows/docs.yml`, now running the same `--strict` build) is prepared for GitHub Pages deployment but **not verified as a real deployment** — Pages must be enabled in repository Settings by an admin first, which this session has no ability to do. |
| 12 | `OMNIFORGE_ROADMAP.md` (root) | Root `ROADMAP.md` was rewritten this session (2026-12-04) into the canonical, contributor-facing roadmap (11 categories, with priority/dependencies/acceptance-criteria/tests/docs for every open item) rather than created as a third, differently-named file — `docs/roadmap.md` remains the exhaustive, item-by-item status matrix behind it. The pre-existing root `ROADMAP.md` this entry originally referred to was itself stale (it described parallel build scheduling as "no scheduler exists yet" when `docs/roadmap.md` already showed it Implemented) — that staleness is now corrected, not just preserved. |

Also done this same 2026-12-04 session, beyond the original 20-phase
list: `docs/EXAMPLES.md` (a full example catalog, 16 entries),
`docs/MAINTENANCE_PLAYBOOK.md`, `docs/REPOSITORY_MAP.md`,
`docs/NEW_MAINTAINER_HANDOFF.md`, `docs/FIRST_CONTRIBUTION.md`,
`docs/ISSUE_REPORTING.md`, `docs/PULL_REQUEST_GUIDE.md`,
`docs/PROJECT_GOVERNANCE.md`, `SUPPORT.md` (root), a `SECURITY.md`
accuracy fix (it only named 2 of what are now 9 adapters), two
documentation-index files for the previously-unindexed `docs/game-types/`
and `docs/game-systems/` directories, and three new automated
validation checks extending `crates/omni-cli/tests/doc_links.rs`
(tutorial-index coverage, example-catalog coverage, workspace
version-inheritance consistency). The root README was also found to
understate its own adapter count ("seven real adapters" when nine
exist, with `java-backend` missing entirely from the list) — fixed.

## 4. CLI commands not yet documented anywhere

Resolved in an earlier session (see
`OMNIFORGE_MASTER_DOCUMENTATION_PROGRESS.md`'s "closed the `rai game *`
CLI documentation gap" entry) — `docs/cli-reference.md` and the root
README's CLI table both document `rai game *` today, and
`crates/omni-cli/tests/doc_coverage.rs` mechanically guards against this
exact regression recurring. This section is left in place as a record
of what was found, not as a current gap.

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
