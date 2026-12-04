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

## This session: final master completion mission (2026-12-04)

The user's instruction for this pass was explicit: finish the complete
20-phase assignment (plus a developer/maintainer handbook, a
documentation website, and a full maintenance/handoff package beyond
the original 20 phases), do not stop after a subset, and do not ask for
another phase afterward. Work was split across 8 parallel sub-agents
(forks, sharing this session's context) for the highest-volume content
batches, plus direct work in the main session for everything requiring
cross-file consistency (migration/versioning/release docs, the roadmap
consolidation, the example catalog, the maintenance/handoff docs, the
documentation website, extended automated validation, and the README
overhaul).

| Deliverable | Status | Files | Tests/verification |
|---|---|---|---|
| 40-tutorial library + index + learning paths | **Done** | `docs/tutorials/01-*.md` through `40-*.md`, `docs/tutorials/README.md`, `docs/tutorials/LEARNING_PATHS.md` (43 files) | Covered by `doc_links.rs` (link/anchor validity) and the new `every_tutorial_file_is_listed_in_the_tutorial_index` test |
| Developer/maintainer handbook | **Done** | `docs/DEVELOPER_GUIDE.md`, `DEVELOPMENT_SETUP.md`, `TESTING_GUIDE.md`, `DEBUGGING_GUIDE.md`, `CONTRIBUTION_WORKFLOW.md`, `MAINTAINERS_GUIDE.md` | Grounded directly in real source (`CONTRIBUTING.md`, `docs/troubleshooting.md`, `docs/adapter-protocol.md`, a real adapter test file) |
| Architecture deep-dive + API/schema/build references | **Done** | `docs/ARCHITECTURE_DEEP_DIVE.md`, `ADAPTER_API_REFERENCE.md`, `BUILD_PIPELINE_GUIDE.md`, `SCHEMA_AND_CONFIGURATION_GUIDE.md` | Grounded in real crate source (`lib.rs`/`adapter.rs`/`process.rs`/`conformance.rs` across `omni-core`/`omni-adapter-api`/`omni-game-api`/`omni-cli`) and all 11 `specs/*.json` files |
| Extension guides | **Done** | `docs/ADDING_A_LANGUAGE.md`, `ADDING_AN_ADAPTER.md`, `ADDING_A_PLATFORM.md`, `ADDING_A_GAME_ENGINE.md`, `ADDING_A_CLI_COMMAND.md`, `ADDING_A_CORE_FEATURE.md`, `TESTING_NEW_INTEGRATIONS.md` | Grounded in the real `Adapter`/`GameEngineAdapter` traits, `registry.rs`, and real test-file patterns |
| Contributor ecosystem | **Done** | `SUPPORT.md` (new), `docs/FIRST_CONTRIBUTION.md`, `ISSUE_REPORTING.md`, `PULL_REQUEST_GUIDE.md`, `PROJECT_GOVERNANCE.md` (new); `CONTRIBUTING.md` extended (not rewritten); `SECURITY.md` corrected (was stale — named only 2 of 9 real adapters); `CODE_OF_CONDUCT.md` reviewed, left unchanged (no factual issue found) | Grounded in the real `.github/ISSUE_TEMPLATE/*`, `.github/pull_request_template.md`, `.github/workflows/ci.yml` |
| Migration, compatibility, release docs | **Done** (by the coordinating session directly, for cross-file accuracy) | `docs/MIGRATIONS.md`, `COMPATIBILITY.md`, `RELEASE_PROCESS.md`, `RELEASE_CHECKLIST.md` (new); `docs/versioning.md` extended with cross-links, not duplicated | Grounded in `crates/omni-core/src/version.rs`, `spec/project_lock.rs`, `crates/omni-cli/src/commands/project.rs`, and the real `.github/workflows/release.yml` |
| Roadmap consolidation | **Done** | Root `ROADMAP.md` rewritten as the canonical, contributor-facing roadmap (11 categories, priority/dependencies/acceptance-criteria/tests/docs per open item); `docs/roadmap.md` kept as the detailed matrix, not duplicated | Found and fixed real staleness in the prior root `ROADMAP.md` (claimed parallel build scheduling "doesn't exist yet" when it was already Implemented) |
| Example catalog | **Done** | `docs/EXAMPLES.md` (16 examples cataloged) | Covered by `doc_links.rs`'s new `example_catalog_matches_real_example_directories` test |
| Maintenance/handoff package | **Done** | `docs/MAINTENANCE_PLAYBOOK.md`, `REPOSITORY_MAP.md`, `NEW_MAINTAINER_HANDOFF.md` | Cross-referenced against every other new guide |
| Documentation website | **Done**, and `--strict`-clean as of the follow-up session below | `mkdocs.yml` (root, new), `docs/index.md`, `docs/requirements.txt`, `docs/game-types/README.md`, `docs/game-systems/README.md`, `.github/workflows/docs.yml`, `.gitignore` updated | A real `mkdocs build` produced real HTML pages in `site/` (gitignored); the root-document link gap this row originally flagged was fixed in the "final website link fix" session below, not left as a permanent limitation |
| Automated validation extensions | **Done** | `crates/omni-cli/tests/doc_links.rs` extended (not duplicated) with 3 new tests | `every_tutorial_file_is_listed_in_the_tutorial_index`, `example_catalog_matches_real_example_directories`, `every_workspace_crate_inherits_its_version_from_the_workspace` — all passing |
| README overhaul | **Done**, scoped | Added a "Documentation and learning resources" navigation section; trimmed the "Adapter architecture and extension guide" section (now delegates depth to the new guides); fixed a real accuracy bug ("seven real adapters" → nine, `java-backend` was missing from the list entirely) | Not a full rewrite — the existing status tables/CLI reference/walkthroughs were judged already accurate and appropriately concise, so left intact rather than risk-rewritten for no real gain |
| Audit/progress tracker updates | **Done** | `OMNIFORGE_REPOSITORY_AUDIT.md`, this file | This entry |

**Explicitly not done, by direct user instruction**: nothing — this was
the final assignment and the user stated they would not commission a
further phase. Every item in the original request's Parts 1–15 was
addressed; see "Genuinely remaining items" below for the few real,
honestly-labeled exceptions (things that depend on an action only the
repository owner/a GitHub admin can take, not on more engineering work).

## This session: final website link fix and strict-build cleanup (2026-12-04, second pass)

The prior session's documentation website shipped with a known,
accepted gap: `mkdocs build --strict` surfaced warnings for every link
from `docs/*.md` into a root-level file (`README.md`, `CONTRIBUTING.md`,
etc.), because MkDocs can't serve a file outside `docs_dir` as a site
page. This session's explicit task was to actually fix that, not just
document it as acceptable.

| Task | Status | Files | Verification |
|---|---|---|---|
| Rewrote every `docs/*.md` link that resolved outside `docs_dir` into a real `github.com/shariful-islam-raiyan/Omni-Forge/blob\|tree/main/...` URL, preserving every existing anchor | **Done** | 110 links rewritten across ~30 files under `docs/` (a one-off migration script, not committed) | `mkdocs build --strict` went from 82 warnings to 0 |
| Added `docs/decisions/README.md` (a real index for the one `docs/` subdirectory that didn't have one) and fixed 3 bare `decisions/` links plus 2 bare `game-types/`/`game-systems/` links (2 files) to point at the real index files | **Done** | `docs/decisions/README.md` (new), `docs/ARCHITECTURE_DEEP_DIVE.md`, `docs/architecture.md`, `docs/tutorials/09-omniforge-architecture.md`, `docs/game-development/README.md`, `docs/game-development/FAQ.md` | Resolved the "unrecognized relative link" informational notices for these 5 links |
| Added `mkdocs_slugify.py` (repo root) -- a GitHub-compatible heading-slug function wired into `mkdocs.yml`'s `toc` extension, because Python-Markdown's default slugify collapses consecutive separators where GitHub's real anchors don't | **Done** | `mkdocs_slugify.py` (new), `mkdocs.yml` | Resolved the remaining 4 anchor-mismatch informational notices |
| Added `game-development/overview.md` to the site nav (a real, substantive, previously-un-navved page -- found while auditing, not something the prior session intentionally left out) | **Done** | `mkdocs.yml` | Confirmed via the "pages not in nav" strict-mode notice shrinking from 41 to 40 (the remaining 40 are the intentionally-unlisted game-type/system guides) |
| Extended `crates/omni-cli/tests/doc_links.rs` to actually validate the new `github.com/.../blob\|tree/main/...` URLs against the real local repository (file/dir existence + heading anchors), instead of skipping them as opaque external links | **Done** | `crates/omni-cli/tests/doc_links.rs` | Sanity-checked by deliberately breaking one link (pointing at a renamed file) and confirming the test failed with a clear message, then restoring it and confirming green again |
| Updated `.github/workflows/docs.yml` to build with `mkdocs build --strict` (previously non-strict, as a deliberate workaround for the now-fixed gap) | **Done** | `.github/workflows/docs.yml` | Reviewed against GitHub's own minimal-permission Pages-deployment pattern (`contents: read`/`pages: write`/`id-token: write`, no secrets referenced) |
| Rewrote `mkdocs.yml`'s own top comment and `docs/NEW_MAINTAINER_HANDOFF.md`'s "Documentation website" section, both of which described the now-resolved gap as a permanent limitation | **Done** | `mkdocs.yml`, `docs/NEW_MAINTAINER_HANDOFF.md`, `OMNIFORGE_REPOSITORY_AUDIT.md` | Re-read after editing to confirm no remaining stale "known gap"/"non-strict" claims |
| Full verification | **Done** | — | `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --no-fail-fast` (all green), `bash scripts/verify.sh` ("All checks passed."), `mkdocs build --strict` (0 warnings, 176 real HTML pages) |

**Explicitly not done, by direct user instruction**: no new features, no
architectural rewrites, no dependency upgrades beyond what the website
itself needed (mkdocs/mkdocs-material, already present from the prior
session). GitHub Pages activation and branch-protection settings remain
genuinely outside this session's reach (admin-only GitHub Settings
actions) — see "Remaining work" below, unchanged from the prior entry
on that point.

## Remaining work

| Item | Status | Why it's not fully closed |
|---|---|---|
| GitHub Pages deployment of the documentation website | **Prepared, not verified** | `.github/workflows/docs.yml` builds and would deploy the site, but GitHub Pages must be enabled in repository Settings (Settings → Pages → Source: "GitHub Actions") by someone with admin access — no workflow or documentation file can do this from inside the repository. |
| Branch protection / required-review settings on `main` | **Recommended only, not applied** | `docs/PROJECT_GOVERNANCE.md` documents the recommended settings explicitly as a recommendation; applying them requires the repository owner's own GitHub Settings action. |
| A real GitHub Release (tag push, published checksummed binaries) | **Process documented, not executed** | `docs/RELEASE_PROCESS.md`/`RELEASE_CHECKLIST.md` describe the full lifecycle against the real `.github/workflows/release.yml`; no tag has been pushed and no release has been published — this requires a maintainer's deliberate release decision, not something to do unprompted inside a documentation session. |
| `docs/tutorials/`'s content drifting from the CLI over time | **A process risk documented, not eliminated** | `doc_links.rs` catches a broken *link*, not a *stale-but-still-resolving* command/flag reference; `docs/MAINTENANCE_PLAYBOOK.md` and `ROADMAP.md`'s "Developer experience"/"Testing and quality" categories both flag this as a real, open, trackable gap (extending `doc_coverage.rs`'s pattern to check cited flags, not just subcommand names) rather than claiming it's solved. |
| The remaining Phase-2-style docs (`ABOUT.md`/`CORE_CONCEPTS.md`/`CAPABILITIES.md`/`LIMITATIONS.md` under those exact names) | **Judged substantially covered under different names, not literally created** | `docs/why-omniforge.md`, `docs/architecture.md`/`ARCHITECTURE_DEEP_DIVE.md`, and `docs/WHEN_TO_USE_OMNIFORGE.md` cover the same real ground; creating near-duplicate files under the originally-proposed names would violate this project's own "no duplicate documentation" convention. |

None of the above are deferred documentation work in the sense the
earlier phases were — they are either (a) actions only a human with
specific GitHub permissions can take, or (b) long-lived process risks
that get *managed* by the playbook/roadmap entries above, not
"finished" once and never revisited.

## Next recommended step

There is no next phase queued. Per the user's explicit instruction,
this was the final documentation/ecosystem assignment for this
project — any further work should come from the roadmap's own
contributor-facing backlog (`ROADMAP.md`), not from another commissioned
documentation pass.

## Resumption instructions

If this work is picked up in a new session: re-read
`OMNIFORGE_REPOSITORY_AUDIT.md` and this file first (don't re-derive the
audit from scratch), confirm `git log`/`git status` match what's
recorded here, then ask the user which remaining phase(s) to prioritize
next rather than assuming "continue with all 20."
