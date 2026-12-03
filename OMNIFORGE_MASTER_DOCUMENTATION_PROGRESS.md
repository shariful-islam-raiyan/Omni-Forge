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

**Commit**: see `git log` for the commit created from this session's
changes (version provenance + creator branding, Phases 7–8).

## Remaining work (not started this session — real gaps, not implied-done)

| Phase | Deliverable | Status |
|---|---|---|
| 2 | `docs/ABOUT.md`, `docs/CORE_CONCEPTS.md`, `docs/CAPABILITIES.md`, `docs/LIMITATIONS.md` | Not started |
| 3 | README overhaul to the full 22-point structure requested | Partially true already (existing README is substantial); not re-audited point-by-point against the Phase 3 list this session |
| 4 | `docs/COMPARISON.md`, `docs/WHEN_TO_USE_OMNIFORGE.md` | Not started |
| 5 | `docs/tutorials/` (~40 files) | Not started — largest remaining item |
| 6 | CLI reference sync/validation mechanism; close the `rai game *` documentation gap | Not started (gap identified in audit §4) |
| 9 | `docs/MIGRATIONS.md`, `docs/COMPATIBILITY.md`, `docs/RELEASE_PROCESS.md` | Not started |
| 10 | Formal release checklist / CI version-consistency check | Not started |
| 11 | `docs/DEVELOPER_GUIDE.md`, `docs/MAINTAINERS_GUIDE.md`, `docs/DEVELOPMENT_SETUP.md`, `docs/TESTING_GUIDE.md`, `docs/ADDING_A_*.md` (4 files) | Not started |
| 12 | `OMNIFORGE_ROADMAP.md` (root) — recommend reusing existing `ROADMAP.md`/`docs/roadmap.md` instead of a third file | Not started; recommend against literal duplication |
| 13 | `docs/BENEFITS.md` | Not started |
| 14 | Additional real-world example write-ups | Not started (examples themselves mostly exist; narrative docs per-example do not) |
| 15 | Default project generation experience — further polish beyond Phase 7/8 | Substantially covered by this session's work |
| 16 | Documentation website | Not started; not yet evaluated whether it's worth the maintenance cost |
| 17 | Broader doc-link/example validation automation | Not started |
| 18 | Translation-ready doc architecture | Not started |

## Next recommended step

Given the remaining scope, the next highest-value phase is **Phase 6's
CLI documentation gap** (closing the undocumented `rai game *` family)
since it's small, concrete, and immediately falsifiable — followed by
user re-prioritization among Phases 2/4/5/11/13 (all pure-documentation,
independent of each other, safe to parallelize across sessions).

## Resumption instructions

If this work is picked up in a new session: re-read
`OMNIFORGE_REPOSITORY_AUDIT.md` and this file first (don't re-derive the
audit from scratch), confirm `git log`/`git status` match what's
recorded here, then ask the user which remaining phase(s) to prioritize
next rather than assuming "continue with all 20."
