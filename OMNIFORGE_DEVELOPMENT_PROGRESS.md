# OmniForge — Development Progress Tracker

**Superseded.** This file covered the 2026-12-02 session (CLI rename to
`rai`, real `rai test`, CI cache-poisoning fix). That session's work is
complete and pushed (commit `f72d472`). For the next session's work —
CI reliability root-causing, the `java-backend` adapter, the real
`windows-desktop` GUI capability, the release workflow, and a fresh
security audit — see:

- `OMNIFORGE_FINAL_COMPLETION_PLAN.md` — that session's task breakdown
  and status.
- `OMNIFORGE_FINAL_COMPLETION_REPORT.md` — the complete writeup,
  including the support matrix and remaining work.

The content below is kept as a historical record of the prior session;
do not treat its "Next task if resuming" section as current — resume
from the two files above instead.

---

Maintained for session continuity. This file records what has been
completed in this development cycle, how it was verified, and what
remains — so work can resume without repeating what's already done.

**Last updated:** 2026-12-02
**Starting point:** `OMNIFORGE_CURRENT_STATUS.md` (audit dated
2026-12-01, commit `9cff09e`) — read first; this file picks up from
there.

---

## Completed this cycle (all verified, not just claimed)

| Item | Status | Evidence |
|---|---|---|
| CLI renamed to `rai` | Done | `[[bin]] name = "rai"` in `crates/omni-cli/Cargo.toml`; `clap`'s `name = "rai"` in `lib.rs`; every doc/script/CI/example reference swept (surgical regex, crate names like `omni-core` deliberately untouched) |
| Deprecated `omni` compatibility binary | Done | `crates/omni-cli/src/main_omni_compat.rs` — prints a deprecation warning, then calls the exact same `omni_cli::run()` as `rai`; zero duplicated logic |
| `default-run = "rai"` fix | Done | Required once two `[[bin]]` targets existed — without it `cargo run -p omni-cli` (used throughout CI/`verify.sh`) refused to run at all. Found by actually running `scripts/verify.sh`, not assumed. |
| Real `rai test` system | Done | `crates/omni-cli/src/commands/test.rs`: explicit `test.targets.<name>` config, or documented per-adapter convention (`cargo test`, `go test ./...`, `npm test`, `pytest`/`unittest discover -s tests`), or honest `notestsfound`. Real subprocess execution via the existing `run_tool` primitive (no shell, controlled env, enforced timeout). `dist/test-report.json` (new schema `omniforge.dev/test-report/v1`). 7 new integration tests (`tests/test_command.rs`) + 2 schema tests, all passing. |
| Two real bugs found and fixed while building `rai test` | Done | (1) `unittest discover`'s default start dir finds 0 tests in a subdir without `__init__.py` on Python 3.14 — fixed with explicit `-s tests`. (2) `Command::new("npm")` can't spawn at all on Windows (`npm` is `npm.cmd`) — fixed by adding `"npm" => ["npm.cmd", "npm"]` to `known_aliases`, with a regression test. |
| GitHub Actions cache-poisoning fix | Done | Split every `actions/cache@v4` into `actions/cache/restore@v4` (every run, read-only) + `actions/cache/save@v4` gated to `push` on `main` only. A PR (including same-repo) can no longer influence what `main` restores. `docs/security-model.md` updated with the precise threat description. |
| `persist-credentials: false` on every checkout | Done | Defense-in-depth; none of these jobs push/fetch authenticated. |
| Creator branding in `rai create` | Done | New optional, additive `project.framework` (credits OmniForge/creator) and `project.metadata` (user's own author/email/license/description, blank by default) fields — schema + Rust struct + a schema round-trip test. Generated project now also gets its own `README.md` and MIT `LICENSE`. |
| New docs | Done | `docs/why-omniforge.md`, `docs/cli-reference.md`, `docs/project-structure.md`, `docs/versioning.md`, `docs/installation.md`, `docs/upgrading.md`, `docs/migration-omni-to-rai.md` — all link-checked against the real file tree (zero broken relative links, verified with a script, not assumed) |
| README overhaul | Done | Creator byline, migration note, updated CLI reference table, cross-links to all new docs, License/Acknowledgements credit |
| CHANGELOG + version bump | Done | All prior "Unreleased" entries (this project had never cut a release before — `Cargo.toml` stayed `0.1.0` since the first MVP commit) plus this cycle's work consolidated under `0.2.0`; `Cargo.toml` workspace version bumped to match. |
| Full verification | Done | `cargo build --workspace`, `cargo test --workspace` (213 passing, 0 failed), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo audit` (only the same 2 pre-existing no-fix-available unmaintained-crate warnings), `scripts/verify.sh` (full pass; Android step's own pre-existing, previously-documented environment-detection flake observed again, not a regression — confirmed by running `rai doctor` directly immediately after and getting `OK`) |

## Not attempted / explicitly out of scope this cycle

Per the mission's own instruction to prioritize a smaller number of
production-quality features over many incomplete ones, and not to spend
a whole session on infeasible cross-platform work:

- **Phase 3 (component/platform architecture improvements)**: the
  existing system (typed inputs/outputs, composition, events, platform
  resolution) was already real and tested per the prior audit; not
  re-architected this cycle beyond what `rai test` needed. Multiple
  implementations per target remains Blocked (pre-existing, a format
  decision, not touched).
- **Phase 9 (new example projects)**: no new example added this cycle;
  existing 11 examples all still build (`scripts/verify.sh`). A
  `test:`-config example is documented in `docs/testing.md` and
  `templates/basic/README.md` but not added as a new standalone example
  directory.
- **Phase 10 (C/C++/Java/Kotlin/Dart/COBOL/PHP/Ruby adapters,
  iOS/Linux/macOS platforms)**: not started. Each genuinely needs either
  a new toolchain this machine doesn't have, or (for iOS/macOS) a
  macOS/Xcode environment this project has never had. Not faked.
- **Adapter-native `test` operation** (an adapter declaring and
  implementing its own `test` capability in the wire protocol, rather
  than project-level config/convention): remains a real, open roadmap
  item — see `docs/testing.md`'s "What this is not" section.
- **Prebuilt binaries / GitHub Releases / a tagged release**: not
  created this cycle. The version bump to `0.2.0` is in `Cargo.toml` and
  `CHANGELOG.md` only — no `git tag`, no GitHub Release, consistent with
  "do not publish a release unless it actually meets that standard" and
  because no actual binary-distribution pipeline exists yet.
- **Independent (non-AI) security review**: not possible for an AI
  assistant to perform on itself; flagged, not faked.

## Known pre-existing issues (not introduced this cycle, not re-verified beyond what's noted)

- `scripts/verify.sh`'s Android-toolchain-detection grep is flakier than
  the underlying `rai doctor` check it depends on — reproduced again
  this cycle (same symptom as the prior audit's finding 3.9): running
  the exact same `rai doctor | grep ...` pipeline twice in a row gave
  different results once. The direct `rai doctor` call always correctly
  reports `android-gradle ... OK`. Not root-caused; documented, not
  silently re-asserted as fixed.
- Live GitHub Actions CI results after this push have **not** been
  observed (this environment has no authenticated `gh`/API access at
  the time of writing) — the workflow YAML was read and reasoned about
  carefully, and the cache-poisoning fix was verified by inspection
  against GitHub's own documented cache semantics, but "the workflow
  file is correct" and "GitHub Actions actually ran it successfully" are
  different claims; only the former is made here.
- Two unmaintained-dependency warnings (`chrono`, `unsafe-libyaml`) have
  no fixed version to upgrade to — unchanged from the prior audit,
  tracked in `docs/security-model.md`, not actionable today.

## Next task if resuming

1. ~~Commit and push this cycle's work~~ — done. Pushed as `af9c9a9`
   (`main`), confirmed synced with `origin/main`. See
   `OMNIFORGE_NEXT_RELEASE_REPORT.md` Section J.
2. If continuing: pick one of the "not attempted" items above, starting
   with either a new example demonstrating `rai test`'s `test:` config
   against a real backend, or a CI-verifiable additional language
   adapter (C or Java, both available on `ubuntu-latest` without a local
   toolchain).
3. Re-check `gh`/API access before claiming any live CI result as
   current.
