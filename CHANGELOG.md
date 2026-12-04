# Changelog

## Unreleased — Full documentation, tutorial, and contributor-ecosystem handoff

The repository's documentation backlog (tracked since the original
20-phase "master documentation" request) is closed: a 40-tutorial
library (`docs/tutorials/`), a full developer/maintainer handbook
(`docs/DEVELOPER_GUIDE.md` and 9 companion guides), seven extension
guides (`docs/ADDING_A_*.md`/`ADDING_AN_ADAPTER.md`), migration/
compatibility/release documentation (`docs/MIGRATIONS.md`,
`COMPATIBILITY.md`, `RELEASE_PROCESS.md`, `RELEASE_CHECKLIST.md`), a
contributor ecosystem package (`SUPPORT.md`,
`docs/FIRST_CONTRIBUTION.md`, `ISSUE_REPORTING.md`,
`PULL_REQUEST_GUIDE.md`, `PROJECT_GOVERNANCE.md`), a rewritten,
canonical, contributor-facing root `ROADMAP.md`, a full example catalog
(`docs/EXAMPLES.md`), a maintenance/handoff package
(`docs/MAINTENANCE_PLAYBOOK.md`, `REPOSITORY_MAP.md`,
`NEW_MAINTAINER_HANDOFF.md`), and a documentation website (MkDocs
Material, `mkdocs.yml`) with a prepared (not yet enabled) GitHub Pages
deployment workflow.

Found and fixed along the way, not just added: the root README's own
adapter count was stale ("seven real adapters" when nine exist,
`java-backend` missing from the list entirely); `SECURITY.md` only
named 2 of 9 real adapters and claimed dependency-vulnerability
scanning wasn't implemented when CI's `dependency-audit` job already
runs it; the root `ROADMAP.md` claimed parallel build scheduling "no
scheduler exists yet" when `docs/roadmap.md` already showed it
Implemented; two stale documentation cross-links (`getting-started.md`
→ a renamed heading, `project-structure.md` → a non-existent
`cli-reference.md#project` anchor) were found and fixed by the new link
checker below.

`crates/omni-cli/tests/doc_links.rs` (added in the prior session) was
extended with three structural checks: every tutorial file is listed in
its own index, every real `examples/` directory is covered by the new
catalog, and every workspace crate inherits its version from the
workspace rather than hardcoding one — all three run as part of the
normal `cargo test --workspace` CI already runs.

**What was verified**: `cargo fmt --check`, `cargo clippy --workspace
--all-targets --all-features -- -D warnings`, and `cargo test
--workspace --no-fail-fast` all green; a real `mkdocs build` produced
175 real HTML pages. **What was not verified**: GitHub Pages deployment
(requires a one-time repository Settings change only a GitHub admin can
make) and the ~40-tutorial library's long-term resistance to CLI drift
(a real, open, tracked process risk — not something a one-time
documentation pass can fully eliminate).

## Unreleased — Closed the `rai game *` CLI documentation gap

`rai game init/validate/engines/doctor/dev/build/export/test/info/
assets/templates` had been real, tested code since the game-engine
orchestration foundation landed, but `docs/cli-reference.md` and the
root README's CLI table never mentioned any of it — the full 11-command
family was entirely undocumented. Closed that gap: `docs/cli-reference.md`
now documents every `rai game` subcommand (syntax, prerequisites, exit
codes, limitations) plus a per-engine capability matrix (godot/unreal/
bevy/unity × detect/validate/import/headless-validate/editor/android/
windows/tests/artifact-inspect) sourced directly from each adapter's own
`game_capabilities()`, not assumed. The root README gained a matching
`rai game` row in its CLI command table.

While auditing the capability claims, re-ran the real, gated
`OMNIFORGE_RUN_BEVY_E2E=1` end-to-end test for `examples/bevy-2d-
platformer` fresh (2026-12-03) to confirm its "built and launched" claim
still holds rather than trusting prior-session text verbatim, and
corrected `examples/bevy-3d-thirdperson`'s status to state plainly that
it was verified once, manually, when added -- unlike
`bevy-2d-platformer`, it has no repeatable automated E2E test covering
it yet. Neither README nor `rai game templates`'s own output should
claim more automated verification than actually exists.

Added `crates/omni-cli/tests/doc_coverage.rs`: a test that walks the
real `clap` command tree (not a hand-maintained list, so it can't drift
from `lib.rs`) and asserts every subcommand, at every nesting depth,
has its name mentioned somewhere in `docs/cli-reference.md` --
confirmed against the pre-fix doc content that it would have caught
this exact regression.

**What was verified**: the new test passes against the updated docs and
was confirmed to fail against the prior doc content (the two newly-
documented words it checks for were absent there); full workspace suite
(`cargo test --workspace --no-fail-fast`), `cargo fmt --check`, and
`cargo clippy --workspace --all-targets -- -D warnings` all green.

## Unreleased — Version provenance for every generated project: `omniforge.lock`, `PROJECT_INFO.md`, `rai project info/version/doctor/upgrade`

Every project `rai create` scaffolds now records the exact OmniForge
version (and a comparable, stable version code) that created it,
machine-readably in a new `omniforge.lock` (schema
`omniforge.dev/project-lock/v1`, core-validated like every other spec
document) and human-readably in `PROJECT_INFO.md`. The version code is
`MAJOR*1_000_000 + MINOR*1_000 + PATCH`, computed once in
`omni_core::version` from Cargo's own `CARGO_PKG_VERSION_{MAJOR,MINOR,
PATCH}` — never a second hardcoded literal.

Four new `rai project` subcommands read and maintain that provenance:
`info` (full picture — who created it, with what, and whether this
installed `rai` still understands its schema), `version` (just the
version fields, for scripting), `doctor` (exits non-zero only on a real
incompatibility — a project's schema newer than this CLI supports — not
merely a missing lock file), and `upgrade` (safely back-fills a missing
lock for a project that predates this feature, honestly stamped with
today's date rather than a fabricated original creation time, and never
silently overwriting an existing compatible lock). This is distinct from
the existing, environment-focused `rai doctor`.

`rai create` also gained `--author <name>`, threaded through to
`omni.yaml`'s `metadata.author`, `PROJECT_INFO.md`, and
`omniforge.lock`'s `project_author` — entirely separate from (and never
affecting) the pre-existing `project.framework.creator` block that
credits OmniForge itself.

**What was verified**: 17 new unit/integration tests across `omni-core`
(version-code derivation, `ProjectLock` construction/round-trip/
(in)compatibility, `omniforge.lock` schema validation, loader read/write
round-trips, corrupt-JSON and unknown-schema-tag rejection) and
`omni-cli` (the full `rai create` → `project info/version/doctor/
upgrade` flow, `--author` propagation, the legacy-project-with-no-lock
path, and a forced future-schema-version failure) — all passing
alongside the full pre-existing workspace suite, `cargo fmt --check`,
and `cargo clippy --workspace --all-targets -- -D warnings`.

## Unreleased — Game-engine orchestration foundation: Godot adapter, Unreal (design-only), `rai game`

Extends OmniForge from a web/backend/Android/Windows build orchestrator
into a genuine (if early) multi-engine *game* development orchestrator.
Godot was selected for the first verified vertical slice over Unreal
Engine after an evidence-based comparison — see
[ADR 0020](docs/decisions/0020-game-engine-selection.md) — because
Unreal requires an Epic account and a 30–100GB install this development
environment can't provide, while Godot's headless CLI and MIT license
fit a machine whose Android SDK was already partially ready but had no
installed game engine at all.

Added: `specs/game-project.schema.json` (core-validated, like
`android-app.schema.json`) and an additive, optional `game.entry` field
on `omni.yaml`; `crates/omni-game-api`'s standalone `GameEngineAdapter`
contract (explicit `supported`/`attempted`/`succeeded` outcomes —
"unsupported" and "supported but blocked" are never faked as a
success); `crates/omni-godot-adapter` (real toolchain discovery, real
`run_tool`-based Godot CLI invocation, real APK/EXE artifact
verification); `crates/omni-unreal-adapter` (real installation/
`.uproject`/UAT discovery; every build-affecting operation reports
BLOCKED since Unreal isn't installed here); `rai game
init/validate/engines/doctor/dev/build/export/test`; and
`examples/open-world-android`, an original GTA-inspired (not GTA) 3D
vertical slice using zero external assets by design.

**What was actually verified**: the full workspace test suite (24 new
unit tests in the new crates, 9 new CLI integration tests), `cargo
fmt`/`clippy -D warnings`, and `rai game validate`/`doctor`/`engines`/
`build android` against both a freshly-scaffolded project and the real
`examples/open-world-android` — including the honest failure path
(`E-GODOT-TOOLCHAIN-MISSING`) since Godot is not installed here.

**What was not verified, stated plainly**: no real Godot binary has
run anywhere in this session — asset import, headless validation,
Android/Windows export, and the example's own gameplay scripts have
never been executed by a real engine. No APK was produced, installed,
or launched. See `OMNIFORGE_GAME_DEVELOPMENT_REPORT.md` for the full,
itemized breakdown.

## Unreleased — `cargo audit` found a real new finding: a yanked transitive dependency

A fresh `cargo audit` run (part of this session's own final verification
pass, independent of CI) found `pin-project-lite 0.2.17` — a transitive
dependency via `futures-util` — had been yanked from crates.io since the
version in the committed `Cargo.lock` was first resolved. Fixed with
`cargo update -p pin-project-lite` (0.2.17 → 0.2.19); re-ran the full
workspace build and test suite afterward (231 tests, 0 failures) to
confirm nothing broke. The two long-standing unmaintained-crate warnings
(`chrono`, `unsafe-libyaml`, both with no fixed upgrade available) are
unchanged and remain a tracked, accepted risk — see `docs/security-model.md`.

## Unreleased — A release workflow exists; no release has been tagged or published

Added `.github/workflows/release.yml`: on a `v*.*.*` tag push, builds
`rai`/`omni` in release mode for Windows (`x86_64-pc-windows-msvc`),
Linux (`x86_64-unknown-linux-gnu`), and macOS Apple Silicon
(`aarch64-apple-darwin`), packages each as a checksummed archive
(`.zip` on Windows, `.tar.gz` elsewhere), and publishes them as GitHub
Release assets with an aggregated `SHA256SUMS.txt`. A `workflow_dispatch`
trigger builds and checksums everything without publishing, for testing
the build logic without creating a real release.

**What was actually verified**: the exact build (`cargo build --release`),
packaging (archive + `LICENSE` + `README.md`), and checksum
(`Get-FileHash`) commands the Windows job runs were executed by hand
against a real release build on this project's own machine; the
resulting archive was extracted and both `rai.exe --version` and
`omni.exe --version` ran successfully from inside it, and the recorded
checksum was confirmed to match a freshly recomputed one. Both
workflow YAML files were parsed and confirmed syntactically valid.

**What was not verified, stated plainly**: the workflow has not yet run
on GitHub Actions' own infrastructure, no `v*.*.*` tag has been pushed,
and no GitHub Release exists. The Linux and macOS packaging steps were
not run locally (this is a Windows development machine) — only their
logic was reviewed, not executed. Do not assume a release is ready to
cut from this entry alone.

## Unreleased — CI is genuinely green across all three OSes for the first time

Confirmed by actually observing the live result (run `47063838416`,
commit `07aad2f`), not assumed: every job — `fmt, clippy, test, build`
on `ubuntu-latest`/`windows-latest`/`macos-latest`, `android-gradle`,
`real-browser E2E`, and `cargo audit` — completed with `success`. This
is the first fully clean run since `macos-latest` was added to the
matrix; every prior run in that window had failed, masked behind
`fail-fast` cancelling the other OSes before their real result was ever
visible (see the CI-investigation entries below for the three real bugs
that were actually hiding behind that).

## Unreleased — A real Win32 GUI surface for `windows-desktop` — no new adapter needed

Investigated whether a real GUI desktop target (carried on the roadmap
since ADR 0016 scoped `windows-desktop` to console-only) needed a new
adapter. It didn't: `windows-desktop`'s template is a complete,
unrestricted Rust source file the project author supplies, and nothing
in the adapter inspects or restricts what Win32 APIs it calls. Proven
directly: a template calling `user32.dll`'s `MessageBoxW` via the same
raw `extern "system"` FFI style `devserver.rs` already uses for
`kernel32.dll` compiled and ran through the *unmodified* adapter on the
first try. The real obstacle ADR 0016 identified — "a blocking GUI call
can't be exercised by an automated test" — turned out solvable without
weakening the test: a background thread in the same template uses
`FindWindowW` to locate the real, on-screen dialog by its exact title and
sends it a real `WM_CLOSE` shortly after it appears, making the whole
round trip (dialog genuinely renders, then genuinely closes) observable
within the adapter's existing 10s run timeout. New `examples/hello-windows-gui`
and a new integration test
(`a_real_win32_gui_dialog_compiles_runs_and_auto_dismisses_cleanly`,
run 5 times in direct succession with zero flakes during this work).
`examples/hello-windows`'s own console-only default stays completely
unmodified — see [ADR 0019](docs/decisions/0019-windows-gui-via-template-not-a-new-adapter.md).

## Unreleased — A real Java backend adapter, and the actual root causes of the remaining CI failures

- **New adapter: `java-backend`.** Same "compile for real, then run the
  real compiled output directly" architecture as `go-backend`/
  `rust-backend` — a real `javac` compiles a component's `.java` source
  into real `.class` bytecode, then a real `java -cp` runs it directly,
  no interpreter involved in running the component's own code. Proven
  genuine by a dedicated test asserting a real Java type error (a
  `String` assigned to an `int`) fails the build with a real `javac`
  diagnostic. New example `examples/hello-java`, built and verified for
  real against Microsoft's OpenJDK 21 (installed via
  `winget install --id Microsoft.OpenJDK.21`, the same "official
  publisher, explicit permission to install toolchains when safe"
  precedent as this project's existing Go install). 8 new white-box
  adapter tests mirroring `go_backend_adapter.rs`'s structure. Wired into
  `scripts/verify.sh` and CI (`actions/setup-java@v4`, Temurin 21).
- **Found and fixed the actual root causes of the Windows/macOS CI
  failures** the previous round's fixes didn't fully resolve (confirmed
  by observing the next real run, not assumed):
  - **Windows**: `resolveTsc()` never actually tried a global `tsc`
    install on Windows in the first place — both a direct `tsc` and
    `npx` are `.cmd` shims there, so the prior code treated them as
    equally unspawnable and went straight to the slower `npx` fallback,
    which then *also* failed a real functional probe
    (`tscActuallyCompiles`) on the actual `windows-latest` runner for
    reasons not fully isolated. Rather than keep guessing npm's global
    install prefix from inside Node (two different guesses each worked
    locally and failed in CI), the real fix asks npm itself
    (`npm root -g`, in the exact shell that just ran
    `npm install -g typescript`) and passes the result through a new,
    explicit `OMNIFORGE_TSC_PATH` environment variable — added to
    `controlled_env()`'s allowlist (not a secret, just a path, still
    independently verified before use) so it actually reaches the
    adapter subprocess, which previously it would not have (adapter
    processes get `.env_clear()` plus a fixed allowlist, not the
    parent's environment).
  - **macOS**: not a timeout-tuning problem either, in the end — a
    genuine race condition in `ManagedProcess::spawn`'s own readiness
    loop. A process that exits immediately without ever printing a
    readiness line has its "stdout closed" signal delivered by a
    separate reader thread, racing against the main loop's own
    `child.try_wait()` check; depending on which won, the exact same
    real event was reported as either `E-DEVSERVER-EXITED-BEFORE-READY`
    or `E-DEVSERVER-EXITED-EARLY` — a genuine, reproduced nondeterminism
    in the implementation, not a flaky test. Fixed by giving the
    reader-thread's channel a brief, bounded chance to report what it
    actually knows before falling back to the generic "exited early"
    diagnostic that carries no information from stdout at all.

## Unreleased — A real adapter-native `test` capability, and the rest of the CI investigation

- **`rai test` now has a genuine adapter-native test capability**, not
  just project-level config/convention detection. Added `Operation::Test`
  handling to the out-of-process wire protocol (a `test_ran: bool`
  response field distinguishes "a real test executed and failed" from
  "the adapter looked and found nothing to test" — the latter falls
  through to convention detection exactly as if the adapter never
  declared `test` at all, never counted as a pass). `python-backend` is
  the first adapter to implement it for real: it looks for a component's
  own sibling `<stem>_test.py` file and runs it directly with the same
  Python interpreter running the adapter itself. New `Adapter::test`/
  `TestOutcome` trait contract in `omni-adapter-api`, a new
  `orchestrator::test_target` resolution path (deliberately skips
  contract validation/build caching, neither of which a test run needs),
  and 3 new end-to-end tests proving a real pass, a real failure with a
  captured traceback, and a correct, honest fall-through when no sibling
  test file exists. See `docs/testing.md`.
- Fixed a real, observed CI flake unrelated to the above: a test
  asserting a freshly-picked ephemeral port stays bindable raced with
  every *other* concurrently-running test that also calls
  `pick_free_port()` and lost, on a loaded `ubuntu-latest` runner — the
  function's own doc comment already discloses this exact TOCTOU window
  as accepted or local dev tooling; the test now retries a few times
  rather than failing on the first unlucky draw, without weakening what
  it actually verifies.

## Unreleased — Root-caused the long-standing CI failures: three real, distinct bugs, not "flaky"

A fresh audit of this repository's actual GitHub Actions run history (26
runs, fetched via the authenticated API — a prior session's own
investigation had been blocked by an unauthenticated rate limit and
concluded only "a flaky runner, not one OS") found that **every single
run since the commit that added `macos-latest` to the test matrix had
failed** — not randomly: the matrix's default `fail-fast: true` behavior
was cancelling the other two OSes' jobs the instant any one job failed,
so only ever one OS's real result was visible per run. Pulling the
actual failure logs (not just job conclusions) for several different
runs found **three different, unrelated, real bugs**, each one
previously invisible behind whichever OS happened to fail first:

- **Windows: a real, reproduced `tsc` lib-resolution failure.**
  `typescript-backend`'s `full_round_trip_type_checks_compiles_and_executes_the_real_script`
  failed twice (2026-11-30, 2026-12-01) with identical
  `error TS2318: Cannot find global type 'CallableFunction'`/`'Object'`
  errors — consistent with an incompletely-extracted `npx`-downloaded
  TypeScript install missing its own `lib/*.d.ts` files, not a code bug.
  Fixed by adding an explicit `npm install -g typescript` CI step so
  `resolveTsc()`'s fast, direct-`tsc` path is what actually runs in CI,
  not the network-dependent `npx` fallback that exists for a developer's
  own machine.
- **macOS: a real dev-server-readiness timeout under CI load.**
  `dev_lifecycle.rs`'s tests failed with
  `E-DEVSERVER-READY-TIMEOUT: 'backend' dev server did not report
  readiness within 10s` — the hardcoded `ready_timeout_ms: 10000` in
  `python-backend`/`node-backend`/`typescript-backend`'s `adapter.yaml`
  is tight enough that a loaded, CPU-constrained `macos-latest` runner
  running many tests concurrently can plausibly exceed it even though
  the real server starts correctly. Bumped to `20000` across all three
  adapters — still fast for real local development, more tolerant of a
  loaded CI runner.
- **Ubuntu: a stale, already-superseded ordering issue** from a much
  older commit (`rai adapter validate`'s own test referenced
  `adapters/go-backend/adapter.yaml` before the `go-backend` adapter had
  been added in a later commit) — confirmed not relevant to the current
  tree; no action needed beyond understanding it was not the current
  bug.
- **`strategy.fail-fast: false`** added to the test matrix — the single
  most important fix here: without it, a future real regression on any
  one OS will keep silently hiding the other two's actual results, the
  same way it hid these three bugs for dozens of commits.

**Follow-up, after actually observing the next real (fail-fast-disabled)
run**: the first attempt above did not fully fix either remaining OS,
and the real logs from *that* run revealed the actual root causes were
different from (and more specific than) the initial diagnosis:

- **Windows: `npm install -g typescript` didn't help, because
  `typescript-backend`'s Windows code path never looked at a global
  install.** `resolveTsc()` on Windows unconditionally went straight to
  the slower `npx --package typescript -- tsc` fallback — a direct
  global `tsc` was never tried there in the first place (both are
  `.cmd` shims Node refuses to spawn without `shell: true`, so the
  original code treated them as equally unusable). Real fix: a globally
  installed `typescript` package's own `bin/tsc` is a plain
  `#!/usr/bin/env node` JavaScript file, not a `.cmd` shim — invoking it
  directly via `node <path-to-tsc>` needs no shell at all. Added exactly
  that as the first choice in `resolveTsc()` (checking both
  `<node.exe dir>/node_modules/typescript/bin/tsc` and
  `%APPDATA%\npm\node_modules\typescript\bin\tsc`, since those were
  confirmed by direct, real testing on this project's own Windows
  machine to differ depending on the Node distribution), falling back to
  the `npx` indirection only when neither is present. Verified locally
  both with and without a global `typescript` install present.
- **macOS: the dev-server genuinely never became ready — not a
  timeout-tuning problem at all.** Every backend dev-server test failed
  identically with zero readiness signal ever received, consistently
  taking the *entire* configured timeout (confirmed at both 10s and
  20s) — not a slow-but-eventually-ready pattern, which is what CPU
  contention would look like. The real cause: Python's stdlib
  `http.server.HTTPServer.server_bind()` calls `socket.getfqdn(host)` to
  set `server_name` — a genuine reverse-DNS lookup, not a string
  operation — and this runs *before* `examples/hello-fullstack`'s
  service script ever prints its `"LISTENING <port>"` line, so a
  slow/hanging reverse-DNS lookup (a known class of issue on some CI
  DNS resolvers, and consistent with every other piece of evidence here)
  is indistinguishable from the server never starting at all. Fixed by
  overriding `server_bind()` in a small `ReadyFastHTTPServer` subclass
  to skip the FQDN lookup entirely and use the literal bind address as
  `server_name` — correct and sufficient for a loopback dev server,
  which never needs a real FQDN. The `ready_timeout_ms` bump to `20000`
  from the first attempt is kept regardless, as a reasonable general
  tolerance improvement, but it was not and could not have been the
  actual fix for this one.

## 0.2.0 — CLI renamed to `rai`, real `rai test`, CI cache-poisoning fix, creator branding

- **The primary CLI executable is now `rai`**, not `omni`. The framework
  is still called OmniForge; crate names (`omni-core`, `omni-cli`, …),
  schema identifiers (`omniforge.dev/...`), and the `omni.yaml` manifest
  filename are unchanged. A deprecated `omni` binary (built from the same
  `omni-cli` crate, zero duplicated logic) keeps working, printing a
  one-line deprecation warning before running — see
  `docs/migration-omni-to-rai.md`. Every doc, script, CI step, and
  example was swept to teach `rai`.
- **`rai test` is a real test runner now, not a stub.** For each target:
  an explicit `test.targets.<name>` command in `omni.yaml` (real
  subprocess, no shell, controlled environment, enforced timeout), or
  absent that, a documented convention detected only when its real
  marker file exists (`cargo test` for `Cargo.toml`, `go test ./...` for
  `go.mod`, `npm test` for a real `package.json` test script,
  `pytest`/`unittest discover -s tests` for a `tests/` directory) — or
  honestly `notestsfound` when neither applies. Writes
  `dist/test-report.json` (new schema, `omniforge.dev/test-report/v1`).
  Found and fixed two real bugs along the way: `unittest discover`'s
  default start directory silently finds zero tests in a subdirectory
  without `__init__.py` (fixed by passing `-s tests` explicitly), and
  plain `Command::new("npm")` fails to spawn at all on Windows because
  `npm` on `PATH` there is a `.cmd` shim (fixed by adding `npm.cmd` to
  `known_aliases`, mirroring the existing `python`/`node` alias
  handling). 7 new integration tests
  (`crates/omni-cli/tests/test_command.rs`) plus 2 schema round-trip
  tests. See `docs/testing.md`.
- **GitHub Actions cache-poisoning fix.** Every job that caches
  `~/.cargo/registry`/`~/.cargo/git`/`target` previously used the
  combined `actions/cache@v4` action, which both restores and saves on
  every run — including a `pull_request` run, a real (if previously
  LOW-severity, no-secrets) risk class GitHub's own documentation warns
  about. Split into `actions/cache/restore@v4` (every run, read-only)
  and a separate `actions/cache/save@v4` gated to
  `github.event_name == 'push' && github.ref == 'refs/heads/main'` — a
  pull request can no longer influence what a trusted `main` run
  restores. Also added `persist-credentials: false` to every
  `actions/checkout` step (none of these jobs push or fetch
  authenticated, so the token has no legitimate use and is now disabled
  outright). See `docs/security-model.md`.
- **Creator branding in `rai create`'s default template.** Generated
  `omni.yaml` now carries a `project.framework` block (name/creator/
  repository — crediting OmniForge and Shariful Islam Raiyan) and a
  separate, user-editable `project.metadata` block (description/author/
  email/license — blank author/email by default, never invented). Both
  are new, fully optional, additive schema fields. The generated project
  also gets its own `README.md` (project-specific walkthrough) and a
  default MIT `LICENSE`, independent of OmniForge's own license. See
  `docs/project-structure.md`.
- New docs: `docs/why-omniforge.md` (honest comparison against Flutter,
  React Native, Electron, Tauri, Bazel, Nx, Turborepo — what each
  actually solves and where OmniForge fits), `docs/cli-reference.md`,
  `docs/project-structure.md`, `docs/versioning.md`, `docs/installation.md`,
  `docs/upgrading.md`, `docs/migration-omni-to-rai.md`.

## 0.2.0 — Real dependency vulnerability scanning in CI, two vulnerabilities fixed

- **`cargo audit` now runs for real on every push/PR**, as its own
  independent `dependency-audit` CI job (so a new advisory never blocks
  the main test gate, but is still a visible result nobody can miss).
  Running it locally against this project's own `Cargo.lock` found two
  real issues: `RUSTSEC-2026-0592` (a stack overflow in `url`'s
  `Url::origin()` on nested `blob:` URLs) and `RUSTSEC-2026-0486` (an
  unsound `rustix` xattr function) — both fixed by pinning to their
  patched versions (`cargo update -p url --precise 2.5.9`, `cargo
  update -p rustix --precise 1.1.6`). Two separate unmaintained-crate
  *warnings* (`chrono`, `unsafe-libyaml`) have no fixed upgrade
  available and are tracked as an accepted risk in
  `docs/security-model.md`, not silently suppressed.
- **`ci.yml` now declares `permissions: contents: read`** at the
  workflow level — least-privilege default for every job's
  `GITHUB_TOKEN`, since none of them push code, create a release, or
  comment on a PR.
- `docs/security-model.md` gained a "Supply-chain security" section
  covering lockfile verification, checksums, the SBOM/dependency-
  confusion/secret-redaction non-findings, and the permissions change
  above, stated precisely rather than claimed in the abstract.

## 0.2.0 — Component outputs and sibling output references, plus a real event-attribute contract

- **Component outputs are now real, not just schema-accepted.** An
  output's `value` must be exactly one `{{input_name}}` placeholder
  relabeling one of the component's own declared inputs (validated in
  `crates/omni-core/src/components.rs`, `E-COMPONENT-OUTPUT-INVALID-REFERENCE`
  for anything else).
- **A composed sibling slot can now consume another slot's output.** A
  slot's `inputs` may reference `${other_slot.output}`; `omni-web-adapter`
  renders sibling slots in dependency order (`order_compose_slots`, a
  real topological sort with cycle detection —
  `E-WEB-COMPOSE-OUTPUT-CYCLE` — and dangling-reference rejection —
  `E-WEB-COMPOSE-OUTPUT-NOT-FOUND`). Proven with a test using slot names
  chosen so plain alphabetical order would get the dependency backwards.
- **Component events are now a real, validated markup contract.** A
  declared event (`interface.events`) can be written as `{{on:name}}` in
  a template, expanding to a real `data-omni-event="name"` HTML
  attribute — needed zero changes to `template.rs`'s renderer. Using an
  undeclared event name fails the build via the pre-existing "undeclared
  placeholder" check. Explicitly **not** wired to any JS behavior — there
  is no JavaScript execution engine in this adapter, and this milestone
  does not add one.
- New example: `examples/component-contracts-demo`, proving both
  mechanisms together against the real compiled CLI (inspected the real
  built HTML, not just test assertions). See
  [ADR 0018](docs/decisions/0018-component-outputs-and-events.md).
- `cargo test --workspace`: 208 passing (199 before this milestone — 4
  new tests in `omni-core`, 5 new in `omni-web-adapter`).
  `scripts/verify.sh`/`ci.yml` extended with a real build-and-grep check
  of the new example.

## 0.2.0 — A real `rust-backend` adapter: Rust compiling to a native executable

- **New adapter: `rust-backend`.** Same architecture as `go-backend`
  (compiles to a real, standalone native executable via a real `rustc`,
  then executes that binary directly — no interpreter involved in running
  the component's own code), but needed **zero** new toolchain install
  and zero new CI configuration: `rustc` is already this entire project's
  own hard dependency. `validate` runs `rustc --emit=metadata` to a
  discarded temp path (a genuine type/borrow-check, writes no runnable
  binary); `compile` runs `rustc -O -o <binary> <source>` into the real
  `app/` output. Proven non-negotiably real by a dedicated test
  (`a_genuine_type_error_fails_both_validate_and_compile`): a real type
  error (a string literal assigned to an `i32`) fails the build with a
  genuine `rustc` diagnostic. See
  [ADR 0017](docs/decisions/0017-rust-backend-adapter.md),
  `examples/hello-rust`, and `crates/omni-cli/tests/rust_backend_adapter.rs`
  (8 tests).
- The component's own `.rs` source is deliberately dependency-free: a
  single file compiled directly with `rustc` (no `cargo`/`Cargo.toml`,
  matching `go-backend`'s one-source-file-per-component granularity) has
  no package manager step to pull in `serde_json`, so it hand-rolls the
  small amount of JSON field reading its own known config shape needs.
- `cargo test --workspace`: 199 passing (191 before this milestone).
  `scripts/verify.sh` extended with a real `hello-rust` build-and-run
  check; `.github/workflows/ci.yml`'s shared gate extended the same way
  across its `ubuntu-latest`/`windows-latest`/`macos-latest` matrix —
  no new CI install step needed.

## 0.2.0 — A real code-level fix for the symlink/junction output-path escape

- **Security fix, not just a doc correction.** A previous milestone added
  a real adversarial test proving `OutputDir::join` (the function every
  adapter calls before writing a build artifact) would follow a
  pre-existing symlink inside the output directory out of the trusted
  root, then "fixed" it by narrowing the documented scope of the
  guarantee rather than closing the gap. This milestone closes it in
  code: a new `omni_core::paths::safe_join_resolving_symlinks` walks a
  join one path component at a time and, for every component that
  already exists on disk, rejects the join if that component is a
  symlink (or, on Windows, a directory junction/reparse point — created
  with `mklink /J`, which needs no elevation) whose real target escapes
  the canonical root. `OutputDir::join`, the dev server's per-request
  path resolution (`crates/omni-cli/src/http.rs`), and `rai package`'s
  target/zip paths (`crates/omni-cli/src/commands/package.rs`) now all go
  through it. Plain `safe_join` is unchanged (still intentionally
  lexical-only, for the handful of callers where `base` isn't yet
  guaranteed to exist).
- **Three new real adversarial tests** in `crates/omni-core/src/paths.rs`,
  all of which actually exercised the real escape on this development
  machine (no "skipping: elevation required" path hit):
  `output_dir_join_rejects_a_symlink_escape`,
  `output_dir_join_rejects_a_windows_junction_escape` (the realistic
  *unprivileged* Windows vector), and
  `output_dir_join_allows_a_symlink_that_stays_inside_root` (the fix must
  not reject ordinary internal structure).
- `docs/security-model.md` and `docs/roadmap.md` updated to describe the
  real fix and its honestly-stated residual TOCTOU risk, replacing
  wording that previously only described the gap.

## 0.2.0 — A real `windows-desktop` adapter: the first desktop target

- **New adapter and new crate: `windows-desktop` (`omni-windows-adapter`).**
  The first OmniForge target that isn't `web`, `backend`, or `android`.
  Same in-process-Rust-shells-out-to-a-real-tool style `android-gradle`
  established: renders a `ui`-kind component's template (the same fixed
  `{{field}}`-substitution style every template-based adapter uses, just
  targeting a Rust string literal — `rust_template.rs`, a sibling of
  `omni-android-adapter`'s `kotlin.rs`) into a real `.rs` file, compiles
  it with a real `rustc` into a real native Windows executable (a
  genuine PE32+ binary — confirmed directly with `file`, not assumed),
  then genuinely **executes** it, keeping captured stdout as a real
  artifact. No GUI window — a console application only; a real
  Win32 GUI surface is architecturally compatible but not attempted in
  this milestone (blocks on user interaction, which a real automated
  test cannot exercise without faking it). See
  [ADR 0016](docs/decisions/0016-windows-desktop-adapter.md),
  `examples/hello-windows`, and
  `crates/omni-windows-adapter/tests/compile.rs` (4 tests) +
  `rust_template.rs`'s own unit tests (5 tests).
- **New schema**: `specs/windows-app.schema.json`
  (`omniforge.dev/windows-app/v1`), registered in
  `omni_core::schema::SchemaKind`.
- **A real gap found and fixed**: the first draft of `validate()` only
  rendered the template and never invoked `rustc`, so `rai check`
  reported success for Rust source `rustc` itself would reject. Fixed by
  running a real `rustc --emit=metadata` type-check in `validate()` —
  writes nothing lasting, catches every real compile error category —
  caught by a dedicated test that failed honestly on the first run.

## 0.2.0 — A real Go adapter, compiling to a native executable

- **New adapter: `go-backend`.** Architecturally distinct from every
  adapter before it: `node-backend`/`typescript-backend`/`python-backend`
  all *interpret* the component's own code, but Go compiles to a real,
  standalone native executable — `go-backend` builds it for real
  (`go build`) and then executes that binary **directly**, no
  interpreter involved in running the component's own code at all.
  `validate` runs a real compile-check to a discarded temp binary
  (writes nothing lasting); `compile` keeps the real executable. Proven
  non-negotiably real by a dedicated test: a genuine type error (a
  string assigned to an `int`) fails the build with a real `go build`
  diagnostic. See
  [ADR 0015](docs/decisions/0015-go-backend-adapter.md),
  `examples/hello-go`, and `crates/omni-cli/tests/go_backend_adapter.rs`
  (8 tests).
- **Go was installed mid-session** via `winget install --id GoLang.Go -e
  --silent` (the official GoLang publisher, free, no credentials) — this
  project's development machine had no Go toolchain before this
  milestone, and the assignment driving this work explicitly permits
  installing a toolchain when safe and practical.
- **A second real, general Windows environment-propagation bug found and
  fixed** (after ADR 0012's `\\?\`-path bug and ADR 0013's `.cmd`-spawn
  bug): `go build`'s default build cache on Windows needs
  `%LocalAppData%` (via Go's `os.UserCacheDir()`), which wasn't in
  `omni_adapter_api::process::controlled_env()`'s allowlist — every
  `go build` invocation failed outright until it was added. General-
  purpose, not Go-specific: any future tool following the same Windows
  convention benefits automatically.
- `go-backend` deliberately declares no `dev` block: the generic
  dev-serve convention assumes the same launcher that runs an adapter's
  wire-protocol script also runs its build output, which doesn't hold
  for a compiled binary that must run as its own process. Documented as
  a real, tracked gap (ADR 0015) rather than worked around per-adapter.

## 0.2.0 — `rai adapter validate`: a real adapter-SDK tool

- **New command: `rai adapter validate <path>`.** Validates a
  third-party or in-progress adapter manifest **on its own** — schema
  validation against `specs/adapter.schema.json`, then the same
  conformance invariants (`omni_adapter_api::conformance::check_manifest`,
  factored out of the existing `check_manifest_invariants` so it can run
  against a bare manifest, not just a live `Adapter` instance) every
  shipped adapter's own test suite already calls. Accepts a directory
  (looks for `adapter.yaml` inside) or a direct file path; `--json` for
  structured output. Does **not** register, load, or execute the
  adapter in any way — no change to this project's "no third-party
  adapter is trusted or run" policy (`docs/security-model.md`). This is
  the concrete tool `docs/adapter-protocol.md`'s extension guide was
  missing: a developer writing a new adapter can now check it against
  the real schema/conformance bar before ever wiring it into
  `crates/omni-cli/src/registry.rs`.

## 0.2.0 — CI matrix expansion (macOS; Node.js in the main gate)

- `.github/workflows/ci.yml`'s main `test` job now also runs on
  `macos-latest` (previously `ubuntu-latest`/`windows-latest` only), and
  installs Node.js explicitly (previously only the separate `browser-e2e`
  job did) so `node-backend`/`typescript-backend`'s tests run for real in
  CI rather than silently skipping. Added explicit build-and-verify steps
  for `examples/hello-node` and `examples/hello-typescript` (real `node`/
  `tsc` execution, real artifact checks), and an `rai seo check web` step
  against `examples/hello-web`. **Configured, not yet observed to run**:
  this environment has no way to trigger or watch a GitHub Actions run
  complete, so this is real, validated-as-syntactically-correct YAML
  (parsed with this project's own `serde_yaml` dependency), not a
  "verified green" claim — the next push to `main` is the real test.

## 0.2.0 — Honest SEO foundations for `web-static`

- **New optional `seo:` block** in the web app manifest
  (`specs/webapp.schema.json`, `omni.yaml`'s `web/app.yaml`): real,
  config-driven `<meta name="description">`, `<link rel="canonical">`,
  Open Graph tags, a minimal `WebSite` JSON-LD block, `robots.txt`, and
  `sitemap.xml` — every field optional, nothing emitted with a guessed
  value (`sitemap.xml`/canonical/JSON-LD are honestly skipped, with a
  clear `I-WEB-SITEMAP-SKIPPED` diagnostic, when `seo.site_url` isn't
  set, rather than written with a relative or placeholder URL). A
  responsive viewport meta and a default-permissive `robots.txt` are now
  always emitted, zero-config. See
  [ADR 0014](docs/decisions/0014-seo-foundations.md) and `docs/seo.md`
  for exactly what's covered and what's deliberately not (no SSR/SSG for
  any other adapter, no multi-page sitemap, no schema.org types beyond
  `WebSite` — this adapter only ever renders one page and has no data to
  honestly back anything richer).
- **New commands: `rai seo check <target>` / `rai seo report
  <target>`.** Real checks against an already-built target's
  `index.html` — title, description, viewport, canonical, single `<h1>`,
  image `alt` text, indexability. `check` exits non-zero on any failure
  (a real CI gate); `report` is the same analysis, always exiting 0.
  `--json` output on both. Never claims a ranking outcome — only reports
  presence/absence of real technical-SEO signals.
- `examples/hello-web` now carries a real `seo:` block and passes `rai
  seo check web` for real, exercised by `scripts/verify.sh`.

## 0.2.0 — A real TypeScript adapter, with genuine type-checking

- **New adapter: `typescript-backend`.** Structurally identical to
  `node-backend` (same wire protocol, same artifact layout) with one real
  difference: it genuinely type-checks and compiles the component's `.ts`
  source with a real `tsc` before running it — `validate` runs
  `tsc --noEmit`, `compile` runs `tsc --strict` for real, both producing
  genuine compiler diagnostics (proven by a dedicated test: a real
  `TS2322` type error correctly fails the build). See
  [ADR 0013](docs/decisions/0013-typescript-backend-adapter.md),
  `examples/hello-typescript`, and
  `crates/omni-cli/tests/typescript_backend_adapter.rs` (8 tests).
- **Real Windows bug found and fixed**: Node's `child_process` refuses to
  spawn a `.cmd`/`.bat` file (what a globally-installed `tsc` or the `npx`
  launcher both are on Windows) without `shell: true` — this project never
  uses `shell: true`. Fixed by invoking npm's own bundled `npx-cli.js`
  (a plain `.js` file) directly with `node` instead, on Windows only; off
  Windows a bare `tsc`/`npx` already works. See ADR 0013 for the full
  story, including why `rai doctor` deliberately does not check `tsc`
  availability for this adapter (it would report a false `MISSING`).
- Fixed a latent float-vs-integer `timeout` bug shared by `node-backend`'s
  and `typescript-backend`'s inner `child_process.spawnSync` calls
  (`Node's timeout option must be an unsigned integer`) — found while
  exercising `typescript-backend`'s longer, split timeout budget for
  real; both are now rounded.

## 0.2.0 — Parallel build scheduling across targets

- **`omni.yaml`'s `build.parallel` field is now acted on** (previously
  stored but ignored). `false` (the default, unchanged) builds targets one
  after another, exactly as before. `true`, with more than one target to
  build, builds each independent target on its own OS thread
  (`std::thread::scope` in `crates/omni-cli/src/commands/build.rs`) —
  real concurrent adapter invocation, not cosmetic. Safe because the build
  cache and output directory are already scoped per target; results are
  assembled into `build-report.json` in the original target-name order
  (never completion order), so the report stays deterministic regardless
  of which adapter finishes first. Proven with two genuinely concurrent,
  different adapters (`web-static` + `node-backend`) in
  `crates/omni-cli/tests/parallel_build.rs`, including failure isolation
  under concurrency. Does not parallelize within one target's own
  component graph — that remains sequential.
- `omni_adapter_api::Adapter` trait objects used across the CLI are now
  `Box<dyn Adapter + Send + Sync>` (was `Box<dyn Adapter>`) to allow
  sharing adapter instances across threads — no change to the trait
  itself or to any adapter implementation, since every shipped adapter was
  already `Send + Sync` by construction (plain owned data, no interior
  mutability).

## 0.2.0 — A second real backend-language adapter (`node-backend`)

- **New adapter: `node-backend`, a second out-of-process `backend`-target
  adapter.** Proves `ProcessAdapter` (`crates/omni-adapter-api/src/process.rs`)
  is genuinely language-neutral, not shaped around Python: `node-backend`
  (`adapters/node-backend/adapter.js`) is a real, dependency-free Node.js
  script that validates a `service`-kind component's inputs, actually
  executes the component's script with a real Node interpreter, captures
  its output, and writes the same runnable-package convention
  (`app/`, `run.sh`, `run.bat`, `run-config.json`, `output.txt`,
  `build-manifest.json`) `python-backend` already produces — zero changes
  to `omni-adapter-api`, `omni-core`, or the orchestrator were needed. See
  [ADR 0012](docs/decisions/0012-node-backend-adapter.md),
  `examples/hello-node` (a complete, buildable example), and
  `crates/omni-cli/tests/node_backend_adapter.rs` (8 white-box tests
  against the real, embedded script and a real Node interpreter).
- **Real bug found and fixed while building this**: canonicalized project
  roots (`std::fs::canonicalize`, used throughout for path-safety checks)
  produce Windows "verbatim" (`\\?\...`) paths. Node.js's own module
  resolution for a child process's main script mishandles this form when
  the path contains a space — `Module._findPath`'s internal `realpathSync`
  threw `EISDIR` on a path it mis-parsed down to just the drive letter, a
  real failure reproduced on this project's own `D:\Omni Forge\...`
  checkout. Fixed generically in `omni_adapter_api::process` via a new
  `display_for_child` helper, applied wherever an already-canonical path is
  handed to *any* external child process's argv/cwd (`execute`, `run_tool`,
  `ProcessAdapter::dev_serve_plan`) — not Node-specific, and not a change to
  the path-safety canonicalization itself. `python-backend` never hit this
  because Python's own path handling tolerates the verbatim form.
- `omni_adapter_api::known_aliases("node")` now tries `node` then `nodejs`
  (the latter for Debian/Ubuntu installs that historically only provide a
  `nodejs` binary), mirroring the existing `python3`/`python`/`py` pattern.
- A project now picks between `python-backend` and `node-backend` per
  component via `implementations.backend.adapter` — both target `backend`;
  neither is a new target name.

## 0.2.0 — A real Android adapter

- **New target: `android`, via a new `android-gradle` adapter.**
  `rai build android` genuinely generates a minimal Gradle project (one
  `Activity`, one `TextView`) and invokes a real, locally-discovered
  Gradle to produce a real, debug-signed APK — verified by re-opening it
  as a zip archive and confirming `AndroidManifest.xml`/`classes.dex` are
  genuinely present, not merely checking the file exists. See
  [ADR 0011](docs/decisions/0011-android-gradle-adapter.md) for the full
  design, and `examples/hello-android` for a complete, buildable example.
  Verified end to end on this project's own Windows development machine,
  against a real Android Studio SDK/JDK + cached Gradle install, both as
  a crate-level test
  (`crates/omni-android-adapter/tests/compile.rs::builds_a_real_apk_end_to_end`)
  and via the real compiled CLI building `examples/hello-android` and
  inspecting the resulting APK with `aapt2 dump badging`.
- **New architecture note: a third adapter style.** `android-gradle` is
  in-process Rust (registered `in-process/v1`, like `web-static`) that
  safely shells out to a real external build tool (Gradle) which does not
  speak OmniForge's own wire protocol — distinct from `web-static`
  (no subprocess at all) and `python-backend` (`out-of-process/v1`, a
  subprocess that *does* speak the wire protocol). New generic primitives
  in `omni-adapter-api` support this: `process::run_tool` (no-shell,
  controlled-environment, bounded-timeout invocation of an arbitrary
  external tool, capturing stdout/stderr/exit status) and
  `process::controlled_env_with` (the existing fixed environment allowlist
  plus a small, explicit set of extra variables a tool genuinely needs —
  `JAVA_HOME`/`ANDROID_HOME` for Gradle).
- New component template model for Android:
  `crates/omni-android-adapter/src/kotlin.rs` mirrors `web-static`'s
  `template.rs` exactly (fixed `{{field}}` substitution, every placeholder
  a declared input) with a Kotlin-string-literal escaper instead of an
  HTML escaper — notably escaping `$` (Kotlin's string-interpolation
  trigger character), which HTML escaping has no equivalent for.
- New schema `specs/android-app.schema.json`
  (`omniforge.dev/android-app/v1`) for the `android` target's entry file
  (`package`, `app_label`, optional `min_sdk`/`target_sdk`/`compile_sdk`,
  `root`), wired into `omni-core`'s central schema validation
  (`SchemaKind::AndroidApp`) the same way `webapp.schema.json` is.
- New toolchain discovery (`omni_android_adapter::toolchain`): finds a
  real Android SDK, JDK, and Gradle distribution via environment
  variables and common installation locations (including scanning
  Gradle's own wrapper distribution cache,
  `~/.gradle/wrapper/dists/*/*/gradle-*`, so this adapter never needs to
  download Gradle itself) — Windows paths verified directly; macOS/Linux
  default paths implemented but not verified on an actual macOS/Linux
  machine (see ADR 0011). `rai doctor` reports exactly what was found
  (or what's missing) for `android-gradle`, via a dedicated code path
  rather than the generic `capabilities.requires` loop other adapters use.
- **Two real, non-obvious bugs found and fixed while building this**,
  both specific to this adapter, neither a regression in existing code:
  1. A Kotlin/Java JVM-target mismatch (Kotlin defaulting to whatever JDK
     actually runs Gradle, Java defaulting to 1.8) that AGP refuses —
     fixed by pinning both to JVM 17 explicitly in the generated
     `app/build.gradle.kts`.
  2. Gradle's own Java-side path canonicalization cannot parse a
     `\\?\`-prefixed Windows extended-length path (which
     `omni_core::loader::find_project_root` correctly returns) when
     passed as a `--project-dir` *argument* — fixed by never passing that
     argument; the generated project directory is set as the child
     process's working directory instead, which Windows itself handles
     natively regardless of the `\\?\` prefix.
  3. A template file's conventional trailing newline, if not trimmed,
     would splice a raw newline into the generated single-line Kotlin
     string literal, producing invalid Kotlin — fixed by trimming it
     before rendering, with a regression test using a template that
     deliberately has one.
- The real end-to-end Gradle-build test is gated behind an explicit
  `OMNIFORGE_RUN_ANDROID_E2E=1` opt-in (in addition to toolchain
  detection) — unlike Python (ubiquitous on CI/dev machines, confirmed by
  this project's existing tests), a *working* Android SDK/JDK/Gradle/AGP/
  Kotlin combination on an arbitrary machine was not something this
  milestone could verify on GitHub-hosted CI runners; this avoids a real
  CI-image version mismatch silently breaking the shared
  `cargo test --workspace` gate for every contributor. `scripts/verify.sh`
  sets the opt-in and still skips gracefully if the toolchain genuinely
  isn't present. `.github/workflows/ci.yml` gained a separate, isolated
  `android` job (same isolation principle as the existing `browser-e2e`
  job) that always opts in — whether it actually passes on GitHub's
  runners was **not** verified as part of this milestone.
- Added 18 tests (138 total; was 120 after the component-composition
  milestone below): 5 in `omni-adapter-api` (the new
  `run_tool`/`controlled_env_with` primitives), 2 in `omni-core` (the new
  android-app schema), 8 unit + 3 integration in `omni-android-adapter`
  (including the real end-to-end Gradle build, gated as described above).

## 0.2.0 — Component composition

- **New: component composition.** A component's `component.yaml` may
  declare `composes`: named slots whose value is another, separately
  authored component's fully-rendered, HTML-escaped output — e.g. a
  `ui.page` component embedding a reusable `ui.navbar` component, rather
  than copy-pasting its markup. See
  [ADR 0010](docs/decisions/0010-component-composition-via-slots.md) for
  the full design and why this doesn't reopen
  [ADR 0003](docs/decisions/0003-template-only-rendering.md)'s rejection
  of a general templating language (no loops, no conditionals, no new
  "execute this string" mechanism — just one more recursive call to the
  same fixed renderer).
- `specs/component.schema.json` gained an optional `composes` field
  (object, slot name → `{component, inputs}`), backward compatible
  (every existing component manifest has none and is unaffected).
- `crates/omni-core/src/components.rs::discover_components` validates
  every `composes` entry at discovery time: the named component must
  already be a declared `dependencies` entry
  (`E-COMPONENT-COMPOSE-UNDECLARED-DEPENDENCY`, reusing the resolver's
  existing dependency graph and cycle detection instead of a second one),
  and a slot name must not collide with a declared input name
  (`E-COMPONENT-COMPOSE-NAME-CONFLICT`).
- `crates/omni-web-adapter`: `template.rs`'s renderer gained a two-variant
  `SlotValue` (`Escaped`/`Raw`) so a composed slot's pre-rendered HTML is
  inserted verbatim while every plain input is still always HTML-escaped,
  exactly as before. `lib.rs` gained `render_component`, a recursive
  rendering function (the former inline root-rendering logic, generalized)
  with its own defense-in-depth recursion-stack cycle guard
  (`E-WEB-COMPOSE-CYCLE`) on top of the resolver's graph-level guarantee.
- New example: `examples/navbar-demo` now demonstrates real composition
  (`ui.page` composing `ui.navbar`), with its own README, wired into
  `scripts/verify.sh` and `.github/workflows/ci.yml`.
- Added 5 tests (120 total; was 115): 3 in `omni-core` (undeclared
  dependency rejected, name conflict rejected, valid slot accepted), 1 in
  `omni-web-adapter`'s template renderer (a raw slot value is not
  double-escaped), 1 end-to-end in
  `crates/omni-web-adapter/tests/compile.rs` (a composed child's
  deliberately script-looking input still comes out escaped once spliced
  into the parent's output).
- **Fixed a real, reproducible test-isolation bug**, found while
  re-verifying this milestone (not caused by it):
  `crates/omni-cli/tests/support/mod.rs::copy_dir_all` — used by
  `fullstack_http.rs`/`dev_lifecycle.rs` to give each test its own private
  copy of an example project — copied `dist/` and `.omniforge/` (build
  output and the local build cache) verbatim along with everything else.
  If the real `examples/hello-fullstack` on disk had ever actually been
  built by hand (e.g. running `scripts/verify.sh`, which does exactly
  that), every subsequent test run inherited real, stale cache entries,
  deterministically turning
  `fullstack_http.rs::editing_the_contract_busts_the_backend_build_cache`'s
  expected first-build cache *miss* into a *hit* and failing the test —
  reproduced, root-caused, and fixed in this milestone (now explicitly
  skips copying both directories; verified by re-populating the real
  example's `.omniforge/cache` by hand and re-running the previously
  failing test, which now passes).

## 0.2.0 — Real packaging, and a public release

- New `rai package <target|all>`: archives an already-built target's
  `dist/<target>/` into a single `dist/<target>.zip`. Generic across any
  target/adapter (packaging a flat output directory needs no
  adapter-specific knowledge) — implemented once at the CLI level, not as
  a new adapter-protocol operation.
- **Corrected a false capability claim**: `adapters/web-static/adapter.yaml`
  previously declared `package` as a supported operation despite the
  `Adapter` trait never having a `package` method and nothing ever
  dispatching it. Removed the claim; `rai package` above is the real
  functionality in its place.
- Added 4 tests (`crates/omni-cli/tests/cli.rs`): a real zip archive is
  produced and read back (not just checked for existence) with content
  matching the on-disk build output, `package all`, and the two failure
  paths (not yet built, unknown target name).
- Published this repository to GitHub for the first time:
  https://github.com/shariful-islam-raiyan/Omni-Forge — added a
  professional README, CONTRIBUTING/SECURITY/CODE_OF_CONDUCT updates,
  GitHub issue/PR templates, and a root `ROADMAP.md`. Verified the
  documented `cargo install --git` installation workflow end-to-end
  (including `rai create`/`check`/`build`/`dev`) from a build produced
  in a directory with no relationship to the original development tree.
- Added 115 tests total (was 111), all passing.

## 0.2.0 — Unified Application Runtime and Developer Experience

- **`rai dev` is now a real, unified, multi-target dev runtime.**
  `rai dev [targets...] [--port NAME=PORT]` builds and serves every
  enabled (or named) target at once: a managed, supervised, real child
  process for any target whose adapter declares dev-serve support (today:
  `backend`), the CLI's own static file server for in-process targets
  (now itself stoppable, and with a per-connection read timeout). Ports
  auto-pick free by default; pin one via `omni.yaml`'s `targets.<name>.dev.port`
  or `--port`. Two targets pinned to the same port is a startup-time
  `E-DEV-PORT-CONFLICT`. See
  [docs/dev-workflow.md](docs/dev-workflow.md) and
  [ADR 0009](docs/decisions/0009-unified-dev-process-lifecycle.md).
- New `omni_adapter_api::devserver` (promoted from a test-only harness):
  spawn + readiness-line detection + bounded timeout, and a real
  graceful-then-hard-kill `stop()` — `SIGTERM` then `SIGKILL` on Unix,
  `CTRL_BREAK_EVENT` then `TerminateProcess` on Windows (verified
  empirically on both the unit-test level and end-to-end against the real
  compiled binary with a genuine OS signal).
- New adapter-manifest capability: `adapter.yaml`'s optional `dev` block
  plus `Adapter::dev_serve_plan`, letting any out-of-process adapter opt
  into dev-serve support by following a documented "runnable-package
  convention" — not a new wire-protocol operation. `python-backend` is the
  one adapter that declares it today. See
  [docs/adapter-protocol.md](docs/adapter-protocol.md).
- **Corrected a false compatibility claim**: the API contract format
  (`specs/api-contract.schema.json`) previously described itself as "a
  subset of OpenAPI 3.1." It isn't — no `openapi` field, no
  `content`/media-type wrapping, draft-07 rather than OpenAPI 3.1's
  2020-12-based dialect. Renamed/redocumented as the small custom
  OmniForge format it actually is; no wire-format change. See
  [ADR 0008](docs/decisions/0008-api-contract-is-a-custom-format.md).
- Added reusable contract validation to the library:
  `ApiOperation::validate_request_body`/`ApiResponse::validate_body`
  (`crates/omni-core/src/spec/api_contract.rs`), replacing ad hoc
  `jsonschema` calls that only lived in one test file.
- **A target's `contract:` is now a real build dependency**, not only a
  test-time check: `rai build`/`rai check` schema-validate the declared
  `api-contract.json` as part of building that target, and its bytes are
  now part of the build cache key (previously, editing the contract did
  not invalidate the cache).
- New real-browser E2E suite (`integration-tests/browser/`, Playwright/
  Chromium, Node-based, additive to — not a replacement for — the Rust
  test suite). Running it for real found and led to fixing a genuine bug:
  the full-stack example's backend never sent CORS headers, so a real
  browser's cross-origin `fetch()` silently failed — something the
  previous "manually verified" claim had not actually caught.
- New `crates/omni-cli/tests/dev_lifecycle.rs` (8 tests) and
  `omni-adapter-api::devserver` unit tests (7 tests) covering the above:
  real startup/shutdown, real child-process cleanup, port conflicts, a
  port already in use, a missing toolchain (partial session and hard
  failure), an unexpected mid-session crash, backward-compatible
  single-target invocation, and bounded graceful-then-hard-kill timing.
- Fixed a test-harness bug (not a production one): `fullstack_http.rs`'s
  `build_backend` helper skipped the canonicalization every real CLI
  command performs via `loader::find_project_root`, which could make the
  out-of-process adapter reject a non-canonical `project_root`/canonical
  `output_dir` pair as "outside the project root" on Windows — previously
  masked whenever a stale build cache produced a hit (skipping the
  adapter call, and the check, entirely).
- Added 23 tests (111 total; was 88), all passing, plus 3 additional
  real-browser tests outside `cargo test`.
- `.github/workflows/ci.yml` gained a separate `browser-e2e` job (so a
  Node-side issue never blocks the core Rust gate).

## 0.2.0 — Full-stack example and API contracts

- New versioned, language-neutral API contract format
  (`specs/api-contract.schema.json`, `omniforge.dev/api-contract/v1`): a
  small custom OmniForge format describing HTTP methods, paths,
  request/response schemas (inline JSON Schema draft-07 fragments), and
  error responses. Loaded/validated by
  `crates/omni-core/src/spec/api_contract.rs`. See
  [docs/api-contract-format.md](docs/api-contract-format.md) and
  [ADR 0006](docs/decisions/0006-api-contract-format.md). (Originally
  described here as "a subset of OpenAPI 3.1" — corrected in the
  Unified Application Runtime milestone below; see
  [ADR 0008](docs/decisions/0008-api-contract-is-a-custom-format.md).)
- New `examples/hello-fullstack`: one project, `web` and `backend` both
  enabled. The backend component script (`svc.api/service.py`) gained a
  `--serve <port>` mode (a documented script convention, not a protocol
  change — [ADR 0007](docs/decisions/0007-backend-dev-server-is-example-scoped.md))
  that starts a real stdlib HTTP server implementing `GET /api/greeting`
  and `POST /api/echo`, exactly as declared in
  `examples/hello-fullstack/backend/api-contract.json`. Its default
  invocation (what `rai build backend` actually runs) is byte-for-byte
  the same one-shot contract every other python-backend component already
  uses — nothing about the build path changed.
- New real browser-side API client (`examples/hello-fullstack/public/api-client.js`),
  shipped through the existing, unmodified `web-static` `public.js` asset
  mechanism — no adapter code changed. Real, documented, and manually
  verified; not covered by an automated browser test this milestone (see
  the example's README and `docs/roadmap.md`).
- New end-to-end test suite `crates/omni-cli/tests/fullstack_http.rs` (7
  tests) plus a test-only process-lifecycle harness
  (`crates/omni-cli/tests/support/mod.rs`): builds the real backend,
  starts it as a real subprocess, and makes real HTTP requests against it
  — success, invalid request data, an unknown route, a backend startup
  failure, a startup timeout, an HTTP-level read timeout, and a
  deliberate contract violation. `omni_adapter_api::process::controlled_env`
  made `pub` so this harness reuses the exact same environment allowlist
  as the real adapter mechanism.
- New `crates/omni-cli/tests/build_all_partial_failure.rs`, proving (not
  changing) that `rai build all` already reports each enabled target's
  status independently and that one target's failure doesn't erase
  another's artifacts.
- `scripts/verify.sh` and `.github/workflows/ci.yml` now also build
  `examples/hello-fullstack` with `rai build all` and verify both
  targets' artifacts.
- Added 12 tests (76 → 88), all passing: 4 API contract schema/parse
  tests, 7 full-stack HTTP end-to-end tests, 1 build-all partial-failure
  test.

## 0.2.0 — Out-of-process adapters

- Real out-of-process adapter execution engine
  (`omni-adapter-api::process`): safe argv-only spawning, controlled
  working directory and environment allowlist, enforced timeouts via
  polling + kill, and full protocol validation (empty/malformed response,
  protocol version/request-id mismatch, unsafe artifact paths).
- New `python-backend` adapter (`adapters/python-backend/adapter.py`): a
  real, stdlib-only, out-of-process Python adapter for `service`-kind
  components on the `backend` target. Validates inputs, actually executes
  the component's script with a real Python interpreter, and produces a
  runnable package (`app/`, `run.sh`, `run.bat`) plus proof-of-execution
  artifacts (`output.txt`, `run-config.json`, `build-manifest.json`).
- New `examples/hello-backend` end-to-end example.
- `crates/omni-cli` gained a `lib` target so adapter failure modes
  (missing toolchain, unsafe paths, unsupported operations) can be tested
  deterministically rather than through flaky environment manipulation.
- Fixed: `rai doctor` could report a working toolchain as missing on
  Windows installs where `python`/`python3` on `PATH` are broken Store
  alias stubs; it now tries the same platform-aware candidate list
  (`python3`, `python`, `py`) adapter invocation itself uses.
- Fixed: `Diagnostic`'s optional fields required `#[serde(default)]` to
  deserialize from JSON that omits an absent field rather than writing it
  as explicit `null` — affects any adapter (not just `python-backend`)
  that hand-writes protocol responses.
- Fixed: `rai clean` could transiently fail on Windows immediately after
  a build that wrote new files, due to real-time antivirus scanning
  locking them briefly; directory removal now retries briefly before
  surfacing a persistent failure.
- Renamed the adapter manifest schema's out-of-process protocol tag from
  the placeholder `jsonrpc/v1` to `out-of-process/v1` (no out-of-process
  adapter existed yet when the placeholder was chosen).
- Added 26 tests (50 → 76), all passing: 11 generic out-of-process
  mechanism tests, 8 `python-backend` white-box tests, 1 CLI-level
  backend end-to-end test, 4 adapter-manifest schema tests, 2 diagnostics
  round-trip tests.

## 0.1.0 — Initial MVP

- Language-neutral project/component/adapter specification (v1 schemas).
- Core engine: config loading + JSON Schema validation, component discovery,
  dependency graph with cycle detection, deterministic build planning,
  content-addressed local build cache.
- In-process `web-static` adapter: renders escaped-template components to a
  real static site (HTML/CSS/JS/public assets) with artifact verification.
- CLI: `create`, `check`, `adapter list`, `doctor`, `build`, `dev`, `test`,
  `clean`.
- Structured build reports and stable diagnostic codes.
