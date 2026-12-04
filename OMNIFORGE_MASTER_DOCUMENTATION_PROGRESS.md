# OmniForge Master Documentation & Ecosystem — Progress Tracker

Tracks execution against the 20-phase "ultimate master repository
documentation, developer experience, versioning, branding & ecosystem"
request. See `OMNIFORGE_REPOSITORY_AUDIT.md` for the underlying findings
this tracker's status column is based on.

**User direction for this pass** (asked directly, since the full request
spans weeks of work): prioritize Phases 7–8 (version provenance +
creator branding) first, implemented for real with tests, before
touching the remaining documentation phases.

## This session

| Phase | Task | Status | Files changed | Tests |
|---|---|---|---|---|
| 1 | Repository audit | **Done** | `OMNIFORGE_REPOSITORY_AUDIT.md` (new) | n/a (read-only audit) |
| 7 | Creator branding in every default project | **Done** — was already partially true (`project.framework` block pre-existed); this session made it machine-verifiable via `omniforge.lock`/`PROJECT_INFO.md` and added `--author` for the project's own, separate attribution | `templates/basic/omni.yaml`, `templates/basic/README.md`, `templates/basic/PROJECT_INFO.md.tmpl` (new), `crates/omni-cli/src/commands/create.rs`, `crates/omni-cli/src/lib.rs` | `cli.rs::create_with_author_flag_propagates_to_manifest_and_lock`, existing `create_check_build_clean_round_trip` extended |
| 8 | Automatic OmniForge version recording | **Done** | `crates/omni-core/src/version.rs` (new), `crates/omni-core/src/spec/project_lock.rs` (new), `specs/project-lock.schema.json` (new), `crates/omni-core/src/schema.rs`, `crates/omni-core/src/spec/mod.rs`, `crates/omni-core/src/lib.rs`, `crates/omni-core/src/loader.rs` | 11 new `omni-core` unit tests (version code, `ProjectLock`, schema validation, loader read/write) |
| 8/9 | Version commands (`project info/version/doctor/upgrade`) + compatibility check | **Done** (narrow scope: detect-and-refuse-too-new-schema; no migration *logic* beyond that, since there is nothing to migrate between yet — still schema v1 everywhere) | `crates/omni-cli/src/commands/project.rs` (new), `crates/omni-cli/src/commands/mod.rs`, `crates/omni-cli/src/lib.rs` | 4 new `omni-cli` integration tests driving the real `rai` binary |
| — | Docs kept in sync with the above | **Done** | `docs/versioning.md`, `docs/project-structure.md`, `docs/cli-reference.md`, `README.md`, `templates/basic/README.md`, `CHANGELOG.md` | n/a |
| — | Full verification | **Done** | — | `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --no-fail-fast` all green (311 passing, 0 failed); manual smoke test of the real `rai.exe` binary through create→info→doctor→upgrade |

**Commits**: `eddb47d` (version provenance + creator branding, Phases
7–8, pushed to `origin/main`) and the commit created for the `rai game
*` CLI documentation closure below — see `git log`.

## Prior session (Phases 7–8)

Pushed as `eddb47d` — version provenance (`omniforge.lock`,
`PROJECT_INFO.md`, `rai project info/version/doctor/upgrade`) and
`--author`-based creator branding. See that commit and the table above
for detail; not repeated here.

## This session: closed the `rai game *` CLI documentation gap (Phase 6)

| Task | Status | Files changed | Tests |
|---|---|---|---|
| Audit every real `rai game` subcommand from source (`crates/omni-cli/src/commands/game.rs`, `crates/omni-game-api`, all four engine adapters' `game_capabilities()`) | **Done** | — (read-only audit) | n/a |
| Document all 11 `rai game` subcommands in `docs/cli-reference.md`: syntax, prerequisites, exit codes, limitations, worked examples, and a per-engine (godot/unreal/bevy/unity) capability matrix sourced from the adapters' own declared capabilities | **Done** | `docs/cli-reference.md` | Covered by the new doc-coverage test below |
| Add a matching `rai game` row to the root README's CLI command table | **Done** | `README.md` | — |
| Fix the one stale self-reference in `docs/game-development/overview.md` ("see cli-reference.md if it gets updated") now that it has been | **Done** | `docs/game-development/overview.md` | — |
| Re-verify (not just re-quote) the Bevy "built and launched" claim: re-ran the real, gated `OMNIFORGE_RUN_BEVY_E2E=1` E2E test for `bevy-2d-platformer` fresh; corrected `bevy-3d-thirdperson`'s status to "verified once, manually, at addition time — no automated E2E test covers it yet" (it does not) | **Done** | `README.md`, `crates/omni-cli/src/commands/game.rs` (the `rai game templates` output text) | Re-ran `builds_a_real_windows_executable_end_to_end` under `OMNIFORGE_RUN_BEVY_E2E=1` — passed |
| Add a documentation-coverage test: walks the real `clap` command tree and asserts every subcommand at every depth is mentioned in `docs/cli-reference.md` | **Done** | `crates/omni-cli/tests/doc_coverage.rs` (new) | 1 new test; confirmed it would have failed against the pre-fix doc content (the words it checks for were absent there) |
| Full verification | **Done** | — | `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --no-fail-fast` all green |

**Scope boundary respected**: did not touch Phases 2/4/5/11/13 (the
documentation backlog) or any other `rai` command's docs beyond the
`game` family — per explicit instruction not to start the full
remaining backlog yet.

## This session: comparison + benefits documentation (Phases 4 and 13)

| Task | Status | Files changed | Tests |
|---|---|---|---|
| Re-inspect current architecture, adapters, CLI surface, tests, and examples from source (not from a prior self-report) before writing | **Done** | — (read-only) | n/a |
| `docs/COMPARISON.md` — full reference table against Next.js, React, Vue, Angular, Svelte, Flutter, React Native, Kotlin Multiplatform, native Android/iOS, Electron, Tauri, Qt, .NET MAUI, Express, NestJS, Django, FastAPI, Spring Boot, Go, Godot, Unity, Unreal, Bevy, Cargo, npm, Gradle, CMake, Bazel; cross-linked with, not duplicating, `docs/why-omniforge.md` | **Done** | `docs/COMPARISON.md` (new) | Covered by the new `doc_links.rs` link checker |
| `docs/WHEN_TO_USE_OMNIFORGE.md` — scenario-by-scenario decision guide, each scenario backed by a real example in this repository | **Done** | `docs/WHEN_TO_USE_OMNIFORGE.md` (new) | Covered by `doc_links.rs` |
| `docs/BENEFITS.md` — every benefit tied to real code/tests/ADRs, plus an explicit costs-and-trade-offs section | **Done** | `docs/BENEFITS.md` (new) | Covered by `doc_links.rs` |
| Fixed two genuinely pre-existing stale anchors found while building the link checker (`docs/getting-started.md`'s link to a renamed heading in `component-specification.md`; `docs/project-structure.md`'s link to a non-existent `cli-reference.md#project` anchor) | **Done** | `docs/getting-started.md`, `docs/project-structure.md` | `doc_links.rs` |
| Linked the three new docs from the root README (new TOC entries + sections) and from `docs/why-omniforge.md` | **Done** | `README.md`, `docs/why-omniforge.md` | `doc_links.rs` |
| Added an automated internal-link/anchor checker across `docs/*.md` + root `README.md`, following `doc_coverage.rs`'s "walk the real structure, don't hand-maintain a list" pattern | **Done** | `crates/omni-cli/tests/doc_links.rs` (new) | 2 new tests |
| Updated `OMNIFORGE_REPOSITORY_AUDIT.md`'s gap table to mark Phases 4 and 13 done | **Done** | `OMNIFORGE_REPOSITORY_AUDIT.md` | n/a |
| Full verification | **Done** | — | `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --no-fail-fast` all green |

**Scope boundary respected**: did not start Phase 5 (the ~40-file
tutorial library) — explicitly deferred by the user pending a separate
scoping discussion once these docs are reviewed.

## Remaining work (not started — real gaps, not implied-done)

| Phase | Deliverable | Status |
|---|---|---|
| 2 | `docs/ABOUT.md`, `docs/CORE_CONCEPTS.md`, `docs/CAPABILITIES.md`, `docs/LIMITATIONS.md` | Not started |
| 3 | README overhaul to the full 22-point structure requested | Partially true already (existing README is substantial); not re-audited point-by-point against the Phase 3 list |
| 4 | `docs/COMPARISON.md`, `docs/WHEN_TO_USE_OMNIFORGE.md` | **Done this session** (see above) |
| 5 | `docs/tutorials/` (~40 files) | Not started — largest remaining item; scope deliberately not yet defined, per explicit instruction |
| 6 | `rai game *` CLI documentation gap | **Done** in a prior session (see above). Remaining in Phase 6's spirit: a similar doc-coverage check could be extended to catch missing *per-argument* documentation, not just missing subcommands — not done, diminishing returns judged low for now. |
| 9 | `docs/MIGRATIONS.md`, `docs/COMPATIBILITY.md`, `docs/RELEASE_PROCESS.md` | Not started |
| 10 | Formal release checklist / CI version-consistency check | Not started |
| 11 | `docs/DEVELOPER_GUIDE.md`, `docs/MAINTAINERS_GUIDE.md`, `docs/DEVELOPMENT_SETUP.md`, `docs/TESTING_GUIDE.md`, `docs/ADDING_A_*.md` (4 files) | Not started |
| 12 | `OMNIFORGE_ROADMAP.md` (root) — recommend reusing existing `ROADMAP.md`/`docs/roadmap.md` instead of a third file | Not started; recommend against literal duplication |
| 13 | `docs/BENEFITS.md` | **Done this session** (see above) |
| 14 | Additional real-world example write-ups | Not started (examples themselves mostly exist; narrative docs per-example do not) |
| 15 | Default project generation experience — further polish beyond Phase 7/8 | Substantially covered by an earlier session's work |
| 16 | Documentation website | Not started; not yet evaluated whether it's worth the maintenance cost |
| 17 | Broader doc-link/example validation automation | **Partially done this session** — `doc_links.rs` covers `docs/*.md` + root `README.md`; the repository's many root-level historical status reports are deliberately out of scope (dated, superseded snapshots, not living docs) |
| 18 | Translation-ready doc architecture | Not started |

## Next recommended step

Phases 4 and 13 are closed. Remaining documentation backlog: Phases
2/5/9/11/16/18, independent of each other and safe to parallelize
across sessions. Phase 5 (the tutorial library) is explicitly on hold
pending a scoping discussion with the user before any files are
created.

## Resumption instructions

If this work is picked up in a new session: re-read
`OMNIFORGE_REPOSITORY_AUDIT.md` and this file first (don't re-derive the
audit from scratch), confirm `git log`/`git status` match what's
recorded here, then ask the user which remaining phase(s) to prioritize
next rather than assuming "continue with all 20."
