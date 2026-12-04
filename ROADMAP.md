# Roadmap

This is the canonical, contributor-facing roadmap: a current summary of
where OmniForge stands, organized by category, plus — for every item
that is **not** yet done — enough detail (priority, dependencies, what's
missing, acceptance criteria, required tests, required docs) for a
contributor to pick it up without talking to the original creator.

This file does **not** duplicate [docs/roadmap.md](docs/roadmap.md),
which remains the exhaustive, item-by-item Implemented/Partial/Planned/
Blocked matrix with a file and a test cited for every row — that file
is the detailed source of truth; this one is the navigable summary and
the place new work gets scoped. If the two ever disagree, trust
`docs/roadmap.md` and the code it cites, and treat the disagreement as
a bug in this file to fix.

Status words mean exactly what they mean throughout this project (see
[README.md](README.md#current-implementation-status)): **Implemented**
(passing test, works today), **Partial** (exists and is exercised, but
incomplete), **Planned** (designed, nothing built), **Blocked** (needs
a decision or external resource — a toolchain, an environment — this
hasn't produced). No delivery dates are given anywhere in this
document, because none are committed.

## Where OmniForge is today (summary)

- **Core engine**: load/validate/discover/resolve/cache/diagnose —
  Implemented, language-neutral, ~44 `omni-core` unit tests.
- **Nine real build-target adapters**: `web-static`, `python-backend`,
  `node-backend`, `typescript-backend`, `go-backend`, `rust-backend`,
  `java-backend`, `android-gradle`, `windows-desktop` — each
  Implemented, most Verified on Windows with macOS/Linux unverified
  (Rust-only ones need no second toolchain, so those are Verified
  outright).
- **Four game-engine adapters**: `godot`, `unreal`, `bevy`, `unity` —
  Bevy is Verified end to end; the other three are real, tested code
  Blocked on a missing real engine install in the reference
  environment.
- **A unified `rai dev`**, a real local build cache, parallel
  cross-target builds, component composition/outputs/events, a declared
  API contract checked against real HTTP responses, and version
  provenance (`omniforge.lock`) — all Implemented.
- **Comprehensive documentation**: 40 tutorials, a full developer/
  maintainer handbook, extension guides, versioning/release/migration
  docs, a comparison/benefits set, and mechanically-enforced CLI-
  reference and internal-link coverage tests.

See [README.md's status table](README.md#current-implementation-status)
for the full current-state summary and
[docs/roadmap.md](docs/roadmap.md) for every individual row.

## How to use this roadmap as a contributor

1. Pick a category below that matches your interest/skill.
2. Read the listed item's "what's missing" and "dependencies" — if a
   dependency you don't have (a macOS machine, a licensed game engine)
   blocks it, pick a different item rather than attempting it anyway.
3. Check `docs/roadmap.md`'s matching row for the most current detail —
   this file is a planning summary, that one is the ground truth.
4. Open an issue proposing your approach first for anything nontrivial
   (see [docs/ISSUE_REPORTING.md](docs/ISSUE_REPORTING.md)) — this
   avoids duplicated effort on a single-maintainer project.
5. Follow [docs/ADDING_AN_ADAPTER.md](docs/ADDING_AN_ADAPTER.md) or the
   relevant `docs/ADDING_A_*.md` guide, meet the item's acceptance
   criteria below, and open a PR per
   [docs/PULL_REQUEST_GUIDE.md](docs/PULL_REQUEST_GUIDE.md).

## 1. Core framework

| Item | Status | Priority | Dependencies | What's missing | Acceptance criteria | Tests required | Docs required |
|---|---|---|---|---|---|---|---|
| Schema version migration tooling | Planned | Low (nothing to migrate between yet) | A real second schema version needing to exist first | Everything in [docs/MIGRATIONS.md](docs/MIGRATIONS.md#how-to-introduce-a-breaking-change-the-future-contract) | Satisfies every point in that document's future contract | Round-trip, rejection, no-op, and corruption-resistance tests (see MIGRATIONS.md) | `CHANGELOG.md` entry, `versioning.md` table update |
| Third-party adapter trust/enablement policy | Planned | Medium | A concrete real-world request for one | A trust model (signing? review queue? sandboxing requirement?) — none designed yet | A documented policy plus at least one working third-party adapter loaded under it | New conformance + security tests for the loading mechanism itself | `docs/security-model.md`, `docs/adapter-protocol.md` policy section |
| Adapter sandboxing beyond argv/env/cwd/timeout | Blocked | Low until third-party adapters exist | The above (nothing to sandbox yet) | A real process-isolation mechanism (containers? WASM? OS sandboxing APIs?) | Demonstrably contains a misbehaving adapter without breaking legitimate ones | Adversarial tests (resource exhaustion, filesystem escape attempts) | `docs/security-model.md` |
| Fine-grained incremental builds within one target's component graph | Planned | Medium | None | Only whole-target cache invalidation exists today; no component-level incrementality | A changed component rebuilds only its own output + dependents, not the whole target | A test proving an unrelated component's cache entry survives | `docs/caching.md`, `docs/BUILD_PIPELINE_GUIDE.md` |

## 2. Programming language integrations

| Item | Status | Priority | Dependencies | What's missing | Acceptance criteria | Tests required | Docs required |
|---|---|---|---|---|---|---|---|
| C/C++ backend adapter | Planned | Medium | A C/C++ compiler (gcc/clang/MSVC) on the build/CI machine | Everything — no design started beyond "it would use `ProcessAdapter` or `run_tool`" | Follows [docs/ADDING_A_LANGUAGE.md](docs/ADDING_A_LANGUAGE.md); a real compile error fails the build with a real compiler diagnostic | Mirrors `go_backend_adapter.rs`'s test shape (round trip, missing toolchain, genuine type/compile error, conformance) | `examples/hello-c` or `hello-cpp`, README/roadmap/cli-reference updates |
| Dart/Flutter adapter | Planned | Low (large scope — a UI framework, not just a compiler) | The Flutter SDK, a packaging/signing story per platform | A fundamentally different kind of adapter than today's script-running ones — closer to `android-gradle`'s shape | A real Flutter app built and run, with explicit scope limits documented (per [COMPARISON.md](docs/COMPARISON.md#cross-platform-ui-frameworks-flutter-react-native-kotlin-multiplatform-net-maui-qt)) | Real build + launch test, gated like the Android E2E test | A new ADR explaining the design choice |
| Swift/COBOL/PHP/Ruby adapters | Planned | Low | A toolchain for each, and (for Swift/iOS) a macOS host | Not designed at all — purely vocabulary in the roadmap today | Same bar as any new language adapter above | Same shape as above | Same shape as above |
| WebAssembly Component Model / WIT cross-language contracts | Planned | Low | None blocking design work; needs a concrete use case | No design started | A worked example showing a WASM component callable from two different adapter languages | New integration tests | A new ADR |

## 3. Platform integrations

| Item | Status | Priority | Dependencies | What's missing | Acceptance criteria | Tests required | Docs required |
|---|---|---|---|---|---|---|---|
| iOS adapter | Blocked | Medium | A macOS host with Xcode | Everything — genuinely cannot be attempted on this project's (Windows) reference machine | A real, run-verified iOS build via `xcodebuild`, following [docs/ADDING_A_PLATFORM.md](docs/ADDING_A_PLATFORM.md) | Real build test on macOS CI runner | New ADR, README/roadmap updates |
| Linux desktop adapter | Planned | Medium | A Linux build/verification environment | `windows-desktop`'s Rust-template approach is the closest analog, but untried on Linux | A real, compiled, executed native Linux binary | Mirrors `crates/omni-windows-adapter/tests/compile.rs` | New ADR (likely extending ADR 0016 rather than replacing it) |
| macOS desktop adapter | Planned | Medium | A macOS build/verification environment | Same shape as Linux, above | Same shape as Linux, above | Same shape as Linux, above | Same shape as Linux, above |
| Android: emulator/device install, release signing, `.aab` output | Planned | Medium | None blocking (SDK already present) | `android-gradle` currently stops at a debug APK with manual inspection only | A real signed `.aab`, and/or a real emulator install-and-launch step | New android-adapter tests, likely still gated behind `OMNIFORGE_RUN_ANDROID_E2E` | ADR 0011 update, cli-reference/roadmap updates |
| Android: multi-screen/Jetpack Compose UI capability | Planned | Low | A larger scope decision — this is a UI-framework-shaped feature, not a small addition | The adapter generates exactly one `Activity`/`TextView` today | A documented, tested path to more than one screen | New android-adapter tests per added capability | ADR, cli-reference update |

## 4. Frontend and backend ecosystem

| Item | Status | Priority | Dependencies | What's missing | Acceptance criteria | Tests required | Docs required |
|---|---|---|---|---|---|---|---|
| Real OpenAPI 3.1 document support | Planned | Low (deliberately deferred, see [ADR 0008](docs/decisions/0008-api-contract-is-a-custom-format.md)) | A concrete consumer who actually needs OpenAPI interop | `omni-core::spec::api_contract` would need a second, OpenAPI-compatible parser/validator alongside the current custom format | Real OpenAPI 3.1 documents validate and drive the same request/response checks `api-contract.json` does today | New contract-validation tests against real OpenAPI fixtures | `docs/api-contract-format.md` update, new ADR |
| `--json` output on `build`/`doctor` | Partial | Low | None | Only `check`/`adapter list` have `--json` today | Every command with structured output supports `--json` consistently | New CLI tests per command, following the existing `--json` test pattern | `docs/cli-reference.md` update |
| Multiple candidate implementations per target with a selection rule | Blocked | Low | A format decision (what selects between candidates — a feature flag? a build profile?) | The format currently allows only one implementation per target per component | A documented selection rule, schema-validated, resolved deterministically | New resolver tests | `docs/component-specification.md` update |

## 5. Mobile and desktop

See categories 2 and 3 above — mobile/desktop gaps are tracked there by
language/platform rather than repeated here.

## 6. Game development

| Item | Status | Priority | Dependencies | What's missing | Acceptance criteria | Tests required | Docs required |
|---|---|---|---|---|---|---|---|
| Real Godot engine invocation (import/export/headless-validate) | Implemented, verification Blocked | High (closest to done) | A real local Godot install | Nothing in the code — only a real binary to run it against | `rai game build android` on `examples/open-world-android` produces a real, installable APK | Un-gate and run the existing adapter's real-invocation tests | Update `docs/game-development/overview.md`'s "Status, honestly" table |
| Real Unreal build-affecting operations | Blocked | Low (very high setup cost — 30–100GB, an Epic account) | A licensed Unreal Engine install | Everything past detection/`.uproject` validation | A real packaged build via UAT/UBT | New unreal-adapter tests mirroring the Godot/Bevy pattern | ADR 0020 update |
| Real Unity build-affecting operations | Blocked | Low | An activated Unity license + Android module | Everything past detection/license/module inventory | A real batchmode build | New unity-adapter tests | ADR 0020 update |
| Bevy `export_android` | Blocked | Medium | `cargo-apk`/`cargo-ndk` + the Android NDK | Not attempted yet | A real, launched Android build from a Bevy project | New bevy-adapter test, gated like the Windows E2E test | `docs/decisions/0020-game-engine-selection.md` update |
| `examples/open-world-android` real run verification | Blocked | High (biggest "almost done" item) | A real local Godot install (same as row 1) | Never opened in a real Godot editor | Opens, runs, and is playable in a real Godot editor/export | Manual verification + a recorded/documented session | `OMNIFORGE_GAME_ECOSYSTEM_STATUS.md` update |
| Godot CI job | Investigated, not added | Medium | None blocking — feasible per investigation | A CI workflow step downloading Godot's (small) release zip and running headless checks | A green CI job exercising real Godot CLI invocations on every push | New CI-only test coverage | `.github/workflows/ci.yml`, `docs/game-development/android-export.md` |

## 7. Developer experience

| Item | Status | Priority | Dependencies | What's missing | Acceptance criteria | Tests required | Docs required |
|---|---|---|---|---|---|---|---|
| Adapter SDK as a separate scaffolded crate / `rai adapter create` | Planned | Medium | None | `rai adapter validate` covers validation; nothing scaffolds a new adapter's starting files | `rai adapter create <id>` generates a conformant `adapter.yaml` + stub implementation ready to fill in | New CLI integration tests | `docs/ADDING_AN_ADAPTER.md` update, cli-reference entry |
| Prebuilt CLI binaries / GitHub Releases | Planned (workflow exists, unused) | High (low effort, high visibility) | None blocking — just needs someone to push a tag | A real tag push and a verified downloaded artifact — see [RELEASE_PROCESS.md](docs/RELEASE_PROCESS.md) | A real GitHub Release exists with checksummed, downloaded-and-tested artifacts | N/A (process, not code) | README.md's "Prebuilt binaries" section, once real |

## 8. Testing and quality

| Item | Status | Priority | Dependencies | What's missing | Acceptance criteria | Tests required | Docs required |
|---|---|---|---|---|---|---|---|
| Reproducibility check (byte-for-byte cross-OS/machine) | Partial | Low | Access to multiple real OS build environments | Only cache-hit-on-rebuild is tested today | A documented, tested byte-for-byte comparison across at least two OSes for one target | A new cross-platform CI comparison job | `docs/roadmap.md` update |
| Fuzz/property testing | Planned | Low | None | No fuzz targets exist for `omni-core`'s parsers/validators | At least one fuzz target (e.g. `omni.yaml` parsing) running without panics on malformed input | A `cargo-fuzz` target + a documented corpus | `docs/TESTING_GUIDE.md` update |
| Tutorial-content staleness checking (beyond broken-link checking) | Planned | Medium | None | `doc_links.rs` catches broken links/anchors, not *stale-but-resolving* content | Some mechanical check that a cited CLI flag/command still exists in the real `clap` tree, extending `doc_coverage.rs`'s pattern | New test extending `doc_coverage.rs`/`doc_links.rs` | This file + `docs/MAINTENANCE_PLAYBOOK.md` |

## 9. Security

| Item | Status | Priority | Dependencies | What's missing | Acceptance criteria | Tests required | Docs required |
|---|---|---|---|---|---|---|---|
| `omni.yaml`'s `security.audit_dependencies` field wired to the CLI | Partial | Low | None | The field is schema-validated and stored but nothing reads it to conditionally run anything | `rai` itself can run a dependency audit step when this field is set, not just CI | New CLI integration test | `docs/security-model.md` update |
| Artifact signing | Planned | Low | A real release pipeline (see category 7) | No design started | Signed release artifacts, verifiable by a published public key | New release-process tests/checks | `docs/RELEASE_PROCESS.md` update |
| Adapter sandboxing | See category 1 | — | — | — | — | — | — |

## 10. Documentation

The large documentation backlog from earlier audits has been
substantially closed as of this pass (comparison/benefits docs,
40 tutorials, the full developer/maintainer handbook, extension guides,
versioning/release/migration docs, contributor ecosystem docs, and a
documentation website). Remaining, smaller gaps:

| Item | Status | Priority | Dependencies | What's missing | Acceptance criteria | Tests required | Docs required |
|---|---|---|---|---|---|---|---|
| Translation-ready documentation architecture | Planned | Low | A real request from a non-English-speaking contributor base | No i18n structure exists (no `docs/en/`, `docs/<lang>/` split, no translation-sync tooling) | A documented process for adding a translated doc tree without forking content | N/A (process) | A new `docs/TRANSLATIONS.md` if/when this is picked up |
| Per-argument CLI documentation completeness check | Planned | Low | None | `doc_coverage.rs` checks subcommand names exist in the reference doc, not that every flag is documented | A test asserting every `clap` arg has some textual match in `cli-reference.md` | Extend `doc_coverage.rs` | This file |

## 11. Community and ecosystem

| Item | Status | Priority | Dependencies | What's missing | Acceptance criteria | Tests required | Docs required |
|---|---|---|---|---|---|---|---|
| Multi-maintainer governance | Planned (single-maintainer today) | Low until the contributor base grows | A real second trusted maintainer | See [docs/PROJECT_GOVERNANCE.md](docs/PROJECT_GOVERNANCE.md) — this is honestly described as a future possibility, not a current structure | A documented decision-making process for more than one maintainer, reviewed and agreed by the existing maintainer | N/A (governance, not code) | `docs/PROJECT_GOVERNANCE.md` update |
| GitHub Discussions (or equivalent) for community Q&A | Planned | Low | A repository-settings change only the owner/admin can make | Not enabled today, per `SUPPORT.md`'s honest current statement | Discussions enabled and linked from `SUPPORT.md` | N/A | `SUPPORT.md` update |

## Newcomer-friendly: how to pick your first issue

If you're new to this project specifically (not just to the roadmap
format): start with [docs/FIRST_CONTRIBUTION.md](docs/FIRST_CONTRIBUTION.md),
which suggests concrete, genuinely small first tasks (a documentation
fix, a missing `--json` flag, a small test gap) rather than anything
listed in this file — most items above assume you're already oriented
in the codebase. Once you've made one small contribution, this
roadmap's category tables are the right place to find your next, larger
one.
