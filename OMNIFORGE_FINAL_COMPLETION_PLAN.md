# OmniForge — Final Completion Plan

**Created:** 2026-12-02 (continuing from `OMNIFORGE_DEVELOPMENT_PROGRESS.md`/`OMNIFORGE_NEXT_RELEASE_REPORT.md`)
**Baseline verified this session:** `git log` at `f72d472`, working tree
clean, synced with `origin/main`. `cargo build/test/fmt/clippy --workspace`
and `cargo audit` all re-run and confirmed matching the prior report (213
tests passing, same 2 no-fix unmaintained-crate warnings). This matched
the reported baseline — no discrepancy found between reports and
implementation at the starting point.

**Critical discovery this session, before any new feature work**: live
GitHub Actions results (fetched via the authenticated API — the stored
git credential already used for `git push` also works for the GitHub
REST API, see commit `8a9c666`) showed **every CI run since `aaae489`
(macOS added to the matrix) had failed**, masked by `fail-fast: true`
cancelling the other OSes before their real result was visible. Three
distinct real bugs were found and fixed — see `CHANGELOG.md`'s
"Root-caused the long-standing CI failures" entry. This is tracked as
task 0 below since it blocks trusting any other CI signal in this plan.

Toolchain inventory actually checked this session (not assumed):
`gcc`/`g++`/`clang`/`cl`/`javac`/`java`/`kotlinc`/`dart`/`cobc` were all
**absent** from `PATH` at session start. `javac`/`java` were made
available by installing Microsoft's official OpenJDK 21 build via
`winget install --id Microsoft.OpenJDK.21` (same "official publisher,
explicit permission to install toolchains when safe" precedent as this
project's existing Go install). C/C++/Kotlin/Dart/COBOL remain
genuinely absent — see the relevant rows below for why each is scoped
as Blocked rather than faked.

---

## Status legend (per the mission's own definitions)

- **COMPLETE** — implemented and verified.
- **IMPLEMENTED** — code exists, full verification incomplete.
- **PARTIAL** — only some required functionality works.
- **BLOCKED** — requires unavailable tools, permissions, or an OS this
  machine doesn't have.
- **NOT STARTED** — not implemented.

## 0. CI reliability (done first — everything else's "tests pass" claim depends on it)

| Task | Status | Evidence |
|---|---|---|
| Root-cause historical CI failures | COMPLETE | 3 distinct bugs found via real log inspection (commit `8a9c666`): Windows `tsc`/npx lib-resolution failure, macOS dev-server-readiness timeout under load, a stale already-superseded Ubuntu ordering issue |
| `fail-fast: false` | COMPLETE | `.github/workflows/ci.yml` — prevents future regressions from hiding behind each other again |
| Windows `tsc` fix | COMPLETE (fix pushed; live run pending at time of writing) | `npm install -g typescript` CI step added |
| macOS timeout fix | COMPLETE (fix pushed; live run pending at time of writing) | `ready_timeout_ms` 10000 → 20000 across 3 adapters |
| Observe a real green (or newly-diagnosed) run after the fix | IN PROGRESS | Run queued at commit `8a9c666` as of this writing; to be confirmed before claiming CI is trustworthy |

## 1. Security and reliability audit (mission section 3)

| Area | Status | Notes |
|---|---|---|
| Path traversal / symlink escape | COMPLETE (re-verified, not re-implemented) | `safe_join`/`safe_join_resolving_symlinks`, tested with real symlink/junction creation — unchanged since the prior session's audit, re-confirmed by re-running the test suite |
| Build output directory isolation | COMPLETE (re-verified) | `OutputDir::remove_all` re-checks containment at delete time; unchanged |
| Cache integrity / cache poisoning | COMPLETE | Local build cache: SHA-256 content-addressed, same-privilege risk only. GitHub Actions cache: fixed last session (restore/save split) |
| Untrusted component/adapter execution | DOCUMENTED, genuinely BLOCKED on scope | No third-party adapter loading mechanism exists — nothing to sandbox yet; re-confirmed by grep, unchanged |
| Subprocess argument handling / shell injection | COMPLETE (re-verified) | No `shell: true`/`cmd /c` found anywhere in a fresh grep this session |
| Env var / secret leakage | COMPLETE (re-verified) | `controlled_env()` allowlist unchanged, test still passes |
| Timeouts / child cleanup | COMPLETE, and one real value tuned this session | `ready_timeout_ms` bumped (see Section 0); `run_tool`/`execute`'s kill-on-timeout unchanged and still tested |
| Windows process spawning/termination | COMPLETE; one new real bug found+fixed | `npm.cmd` alias fix (last session); `CTRL_BREAK_EVENT` graceful stop unchanged |
| Adapter protocol validation | COMPLETE (re-verified) | protocol/version/request-id validation unchanged, tested |
| Malformed YAML/JSON/schema handling | COMPLETE (re-verified) | `jsonschema` validation path unchanged |
| Cyclic dependency resolution | COMPLETE (re-verified) | `graph.rs` cycle detection unchanged, tested |
| Supply-chain / `cargo audit` | COMPLETE | Re-run this session: same 2 no-fix-available unmaintained warnings, no new advisories |
| ZIP/package extraction safety | COMPLETE (N/A re-confirmed) | Still no extraction code path anywhere — `rai package` only creates archives |
| Temp-file handling | COMPLETE (re-verified) | `tempdir()`/`mkdtempSync` usage unchanged |
| Concurrent build race conditions | COMPLETE (re-verified) | Parallel build tests unchanged, still passing |
| CI permissions / token exposure / cache boundaries | COMPLETE | `persist-credentials: false` + cache restore/save split (last session); re-confirmed this session |
| Unsafe defaults in generated projects | COMPLETE (re-verified) | `rai create`'s template still has no secrets, blank author/email by default |

**Verdict**: no new high/critical issue found this session beyond what
the real CI-failure root-causing surfaced (which were reliability bugs,
not security bugs). Full detail in the final report.

## 2. Component architecture (mission section 4)

| Capability | Status | Evidence |
|---|---|---|
| Typed inputs, required/optional, defaults, type validation | COMPLETE | `components.rs`, schema-validated, tested |
| Outputs | COMPLETE | Single-relabeling, validated, tested (ADR 0018) |
| Events | COMPLETE, deliberately not wired to runtime behavior | `data-omni-event` attribute, no JS engine exists to wire it to — documented, not faked |
| Named slots / composition | COMPLETE | `composes`, recursive rendering, tested (ADR 0010) |
| Dependency resolution | COMPLETE | `graph.rs`, cycle detection |
| Platform-specific implementations | COMPLETE | `implementations.<target>` per component, resolved per enabled target |
| Language-specific implementations | COMPLETE | 5 real backend languages resolve through the same mechanism |
| Clear diagnostics for missing implementation | COMPLETE | `E-RESOLVE-NO-IMPLEMENTATION` and friends, tested |
| Multiple candidate implementations per target + selection rule | BLOCKED | Format allows exactly one implementation per target per component; needs a format decision (ADR) before any code — tracked, not started this session given the scope budget below |

This session's work: verify and document (above), not reimplement — the
mission's own instruction when prior art already exists. No regression
found.

## 3. `rai test` (mission section 5)

| Task | Status |
|---|---|
| Explicit per-target test commands | COMPLETE (last session) |
| Multiple targets, timeouts, exit codes, structured reports | COMPLETE (last session) |
| Adapter-*provided* test capability (a real protocol operation, not just project config) | NOT STARTED until this session → planned here: add `Operation::Test` to the out-of-process wire protocol, wire at least one adapter to implement it for real |
| Windows-correct subprocess execution | COMPLETE (the `npm.cmd` fix, last session) |

## 4. Language adapter expansion (mission section 6)

| Language | Toolchain check (this session) | Plan |
|---|---|---|
| C | `gcc`/`clang`/`cl` all absent from PATH | BLOCKED — not installing a full C toolchain this session (MSVC needs Visual Studio Build Tools, a large install; MinGW via winget is plausible but scoped out to focus on one new adapter done well) |
| C++ | same as C | BLOCKED, same reasoning |
| **Java** | absent at session start; **installed this session** (Microsoft OpenJDK 21 via winget, official publisher) | **IMPLEMENTED this session** — new `java-backend` adapter, real `javac` compile + `java` run, mirroring `go-backend`/`rust-backend`'s "compile once, run the real executable/class directly" shape |
| Kotlin (general-purpose, not the existing Android template) | `kotlinc` absent | BLOCKED — would need a separate large install; the existing Android Kotlin *template* is correctly not conflated with this per the mission's own instruction |
| Dart (standalone, not Flutter) | `dart` absent | BLOCKED |
| COBOL | `cobc` (GnuCOBOL) absent | BLOCKED — genuinely speculative per the existing roadmap; not installed this session given the time budget went to Java instead |

## 5. Platform expansion (mission section 7)

| Platform | Status | Plan |
|---|---|---|
| Web (static) | COMPLETE, unchanged | No new gaps found this session |
| Android (debug APK) | COMPLETE, unchanged | Release signing/`.aab` remain genuinely NOT STARTED — no signing keystore story exists; not fabricated |
| Windows console | COMPLETE, unchanged | |
| **Windows GUI** | NOT STARTED → investigated this session | A real Win32 GUI (`MessageBoxW` at minimum) as a distinct capability from the console target — see Section 7 task below |
| Linux desktop | BLOCKED | No Linux machine to build/verify on |
| macOS desktop | BLOCKED | No macOS machine to build/verify on |
| iOS | BLOCKED | No macOS/Xcode environment |

## 6. Prebuilt releases (mission section 8)

| Task | Status |
|---|---|
| Release workflow (build, checksum) design | **COMPLETE** — `.github/workflows/release.yml` added; build/package/checksum logic validated by hand against a real release build on this machine (extracted archive's `rai.exe`/`omni.exe` both ran, checksum confirmed to match) |
| Actual GitHub Release publication | **NOT ATTEMPTED**, deliberately — no tag pushed, no live run of the release workflow, no release cut. See `OMNIFORGE_FINAL_COMPLETION_REPORT.md` for exactly what would be needed to do this safely. |

## 7. Final outcome (superseding the "execution order" below)

All eight numbered steps below were completed in this session, not just
planned. Final state, in brief (full detail in
`OMNIFORGE_FINAL_COMPLETION_REPORT.md`):

- **CI is genuinely green across all three OSes**, confirmed by observing
  two consecutive live runs succeed (`07aad2f`, `51a9084`) after the real
  root-cause fixes (fail-fast masking, Windows `tsc` resolution, a real
  macOS `devserver` race condition, a macOS Python `socket.getfqdn()`
  stall).
- **Security re-audit**: no new high/critical issue; one new real
  finding (a yanked transitive dependency, `pin-project-lite`) found by
  a fresh `cargo audit` and fixed.
- **Component architecture**: re-verified as already real and tested;
  not reimplemented, per the mission's own instruction to verify
  existing work rather than redo it.
- **Adapter-native `rai test`**: implemented for real (`Operation::Test`
  wire-protocol round trip, `python-backend`'s sibling-test-file
  convention, 3 new end-to-end tests).
- **New language adapter**: `java-backend`, real `javac`/`java`,
  verified against a real installed JDK, 8 new tests, new
  `examples/hello-java`.
- **Windows GUI**: investigated and found already architecturally
  supported by the existing `windows-desktop` adapter with zero code
  changes — proved it with a real, auto-dismissing `MessageBoxW` example
  and a new, repeatedly-verified-non-flaky integration test.
- **Release workflow**: built and locally validated; not triggered live,
  no tag pushed.

See `OMNIFORGE_FINAL_COMPLETION_REPORT.md` for the complete writeup,
support matrix, and remaining work.
