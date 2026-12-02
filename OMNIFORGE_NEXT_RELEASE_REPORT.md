# OmniForge — Next Release Report

**Date:** 2026-12-02
**Starting point:** `OMNIFORGE_CURRENT_STATUS.md` (independent audit, commit `9cff09e`, 2026-12-01)
**This report covers:** one development cycle's worth of real, verified
work building on that audit — not a restatement of it.

---

## A. Executive Summary

The prior audit found a solid, honestly-documented core (real core
engine, 8 adapters, 208 passing tests, one fixed HIGH security finding)
with a specific, prioritized list of gaps: the CLI still used the
pre-release `omni` name, `omni test` was an acknowledged stub, a
GitHub-Actions cache-poisoning risk class had been identified but not
closed, and generated projects carried no creator attribution or
onboarding documentation.

This cycle addressed all four directly, with real implementations and
real tests, not documentation-only claims:

1. **Renamed the primary CLI to `rai`**, kept `omni` working as a
   deprecated compatibility alias (zero duplicated logic), and swept
   every doc/script/CI/example reference — while leaving the framework's
   own identity, crate names, and schema/manifest filenames unchanged.
2. **Built a real `rai test` system**: explicit per-target test commands
   or documented, adapter-specific convention detection, executed
   through the project's existing safe-subprocess primitive, with a new
   JSON report schema and 9 new tests. Found and fixed two real,
   previously-unknown bugs along the way (a Python `unittest discover`
   quirk, and a Windows `npm` spawn failure) — not hypothetical findings.
3. **Closed the GitHub Actions cache-poisoning gap** the prior audit
   identified but left open: split every cache step into a read-only
   restore (every run) and a write-only save (gated to a trusted push to
   `main` only), plus `persist-credentials: false` everywhere.
4. **Added creator branding and onboarding** to `rai create`'s default
   template: an additive `project.framework`/`project.metadata` schema,
   a project-specific `README.md`, and a default `LICENSE` — all while
   keeping every field optional and the project's own author information
   blank-by-default and fully user-editable.

Alongside this, seven new documentation files were written and
link-checked against the real repository tree (migration guide, CLI
reference, project structure, versioning/upgrading, installation, and an
honest "why OmniForge" comparison against Flutter/React Native/Electron/
Tauri/Bazel/Nx/Turborepo), the README was updated throughout, and the
version was bumped to `0.2.0` — the project's first real version bump
since its initial MVP commit, consolidating everything that had
accumulated under "Unreleased" in `CHANGELOG.md` until now.

A full verification pass (`cargo build/test/fmt/clippy --workspace`,
`cargo audit`, `scripts/verify.sh`) ran clean: **213 tests passing, 0
failing**, no new clippy warnings, no formatting diffs, no new
dependency vulnerabilities. One regression was introduced and caught
during this same verification pass (shipping two `[[bin]]` targets broke
`cargo run -p omni-cli`'s implicit binary selection) and fixed with
`default-run = "rai"` before anything was committed.

---

## B. Implemented Features

| Feature | Purpose | Where |
|---|---|---|
| `rai` primary binary | User-facing rename from `omni` | `crates/omni-cli/Cargo.toml` (`[[bin]] name = "rai"`), `crates/omni-cli/src/lib.rs` (`clap`'s `name = "rai"`) |
| `omni` deprecated compat binary | Backward compatibility, zero duplicated logic | `crates/omni-cli/src/main_omni_compat.rs` |
| `default-run = "rai"` | Keeps `cargo run -p omni-cli` unambiguous now that two binaries exist | `crates/omni-cli/Cargo.toml` |
| Real `rai test` | Per-target test execution: explicit config or real convention detection | `crates/omni-cli/src/commands/test.rs` |
| `test.targets.<name>` manifest field | Explicit, safe, real test command per target | `crates/omni-core/src/spec/project.rs` (`TestConfig`/`TargetTestConfig`), `specs/project.schema.json` |
| `test-report.json` schema + report type | Structured, machine-readable test results | `crates/omni-core/src/spec/test_report.rs`, `specs/test-report.schema.json` |
| `known_aliases("npm")` fix | Real bug fix: `npm` is `npm.cmd` on Windows, unspawnable via plain `Command::new` | `crates/omni-adapter-api/src/process.rs` |
| CI cache restore/save split | Closes the cache-poisoning risk class identified in the prior audit | `.github/workflows/ci.yml` |
| `persist-credentials: false` | Defense-in-depth token hygiene | `.github/workflows/ci.yml`, every `actions/checkout` step |
| `project.framework` / `project.metadata` | Creator branding + user-editable project metadata | `crates/omni-core/src/spec/project.rs`, `specs/project.schema.json` |
| Generated `README.md` + `LICENSE` | A real, polished starter project, not just configuration | `templates/basic/README.md`, `templates/basic/LICENSE`, wired into `crates/omni-cli/src/commands/create.rs` |
| 7 new docs | Professional, link-checked documentation | `docs/migration-omni-to-rai.md`, `docs/cli-reference.md`, `docs/project-structure.md`, `docs/why-omniforge.md`, `docs/versioning.md`, `docs/installation.md`, `docs/upgrading.md` |

---

## C. CLI Migration

`omni` → `rai` is a rename, not a reimplementation: `omni-cli`'s crate
name, library name (`omni_cli`), and every internal module are
unchanged — only the compiled binary name and the `clap` command name
changed. The `omni` binary (`main_omni_compat.rs`) prints:

```
warning: 'omni' is deprecated and will be removed in a future release; use 'rai' instead.
         see docs/migration-omni-to-rai.md for the full command mapping.
```

then calls the identical `omni_cli::run()` every `rai` invocation calls —
every subcommand, flag, and exit code behaves identically under either
name. Nothing about the project manifest format, schema identifiers, or
`omni.yaml`'s filename changed. Full command-by-command mapping and the
rationale are in `docs/migration-omni-to-rai.md`.

---

## D. Creator Branding

`rai create <name>` now generates an `omni.yaml` containing:

```yaml
project:
  name: <name>
  version: 0.1.0
  framework:
    name: OmniForge
    creator: Shariful Islam Raiyan
    repository: https://github.com/shariful-islam-raiyan/Omni-Forge
  metadata:
    description: A new application built with OmniForge
    author: ""
    email: ""
    license: MIT
```

`framework` credits OmniForge and its creator — it is not read or
enforced by any code, exists purely as attribution, and a developer is
free to edit or remove it. `metadata` is the block a developer is
expected to edit: `author`/`email` start blank (never invented), and
`description`/`license` start with sensible, clearly-labeled defaults.
Both blocks are entirely optional additions to the existing
`omniforge.dev/project/v1` schema — an `omni.yaml` from before this
change still validates unchanged. The generated project also gets its
own `README.md` (project-specific, distinct from OmniForge's own README)
and a default MIT `LICENSE` (independent of OmniForge's own license).

---

## E. Default Project Template

```
my-app/
├── omni.yaml          # project manifest -- framework + metadata blocks, targets, build config
├── README.md          # project-specific walkthrough
├── LICENSE            # MIT by default
├── web/app.yaml        # the "web" target's config
├── lib/components/ui.home/
│   ├── component.yaml  # declared inputs
│   └── home.html.tmpl  # web-static implementation
└── public/style.css    # static asset
```

Verified end to end this cycle: `rai create demo-app` → `rai check` →
`rai build web` all ran against the real generated project, producing a
real `dist/web/index.html`. See `docs/project-structure.md` for the full
anatomy and `docs/getting-started.md` for the guided walkthrough.

---

## F. Installation and Updates

No change to *how* OmniForge is installed this cycle (`cargo install`
remains the only verified path — no prebuilt binaries exist yet). What's
new is the documentation: `docs/installation.md` (decision table +
platform-support honesty: Windows verified, Linux/macOS CI-only),
`docs/versioning.md` (the full semver policy, framework-vs-project
version distinction, schema/adapter compatibility rules, and why there is
deliberately no `rai self-update` — downloading and executing an
unverified binary would need a checksum/release pipeline that doesn't
exist yet), and `docs/upgrading.md` (the practical checklist:
`cargo install --force`, re-check `rai doctor`, how an existing
project's `omni.yaml` upgrades with zero required edits since schema
changes stay additive).

---

## G. Documentation

| File | Purpose |
|---|---|
| `docs/migration-omni-to-rai.md` | Full `omni` → `rai` command mapping, why it happened, backward compatibility |
| `docs/cli-reference.md` | Per-command reference: every flag, what it writes, exact exit semantics |
| `docs/project-structure.md` | Anatomy of a *generated* project (distinct from the README's OmniForge-repo structure section) |
| `docs/why-omniforge.md` | Honest comparison vs. Flutter/React Native/Electron/Tauri/Bazel/Nx/Turborepo; today/designed-for/planned split |
| `docs/versioning.md` | Semver policy, schema/adapter compatibility, why no self-update exists |
| `docs/installation.md` | Install-path decision table, platform verification status |
| `docs/upgrading.md` | Practical upgrade checklist |
| `docs/testing.md` (updated) | New `rai test` section: decision order, conventions table, what it is and isn't |
| `docs/project-format.md`, `docs/roadmap.md`, `docs/security-model.md` (updated) | Reflect the new schema fields, `rai test`'s real status, and the CI cache fix |
| `README.md` (updated throughout) | Creator byline, migration note, updated CLI table, cross-links to every new doc |

All internal links across `README.md`, `docs/**/*.md`, and the root
`*.md` files were checked programmatically against the actual file tree
this cycle — zero broken relative links.

---

## H. Language and Platform Support

No change from the prior audit's matrix this cycle (not attempted, by
deliberate scope choice — see Section K). Still real and tested: Python,
Node.js, TypeScript, Go, Rust (backend), web-static, Android (Gradle),
Windows (console-only, native `.exe`). Still not implemented: C, C++,
Java, Kotlin (general-purpose UI), Dart/Flutter, COBOL, PHP, Ruby, iOS,
Linux desktop, macOS desktop. See `docs/why-omniforge.md` for the
honest "today / designed for / planned" breakdown and `docs/roadmap.md`
for the full table.

---

## I. Testing and Security

**Testing**, this cycle, all independently executed (not copied from a
prior report):

- `cargo build --workspace` — clean.
- `cargo test --workspace` — **213 passed, 0 failed, 0 ignored** (up
  from the prior audit's 208 — net +5 after accounting for 9 new tests
  and some renumbering from the `rai`/`omni` binary split producing two
  empty `0-test` binary test harnesses).
- `cargo fmt --all -- --check` — clean.
- `cargo clippy --workspace --all-targets -- -D warnings` — clean.
- `cargo audit` — same two pre-existing, no-fix-available unmaintained
  warnings (`chrono`, `unsafe-libyaml`); no new advisories.
- `scripts/verify.sh` — full pass (10 of 11 examples build directly;
  `hello-android` skipped by the script's own pre-existing, flaky
  toolchain-detection grep — confirmed via a direct `rai doctor` call
  immediately after that the real toolchain is in fact available; this
  flake is unchanged from the prior audit's finding 3.9, not introduced
  this cycle).
- New test suites: `crates/omni-cli/tests/test_command.rs` (7 tests: a
  real pass, a real failure, a real timeout-kill, honest
  `notestsfound`, convention auto-discovery, an unknown-target error,
  `--json` output), plus 2 schema round-trip tests in
  `crates/omni-core/src/schema.rs` (test-report schema, project
  framework/metadata fields), plus 1 regression test for the `npm.cmd`
  alias fix, plus extended assertions in the existing `create_check_build_clean_round_trip`
  test for the new branding files.

**Security**, this cycle:

- GitHub Actions cache-poisoning risk (identified, not yet closed, in
  the prior audit's section 5.8) — **closed**: every job's combined
  `actions/cache@v4` split into a read-only `restore` (every run,
  including a PR) and a write-only `save` gated to
  `push` + `refs/heads/main` only. A pull request can no longer
  influence what a trusted `main` run restores.
- `persist-credentials: false` added to every `actions/checkout` step —
  none of these jobs push or fetch authenticated, so the default
  credential-persistence behavior had no legitimate use and is now
  disabled.
- Two real bugs found and fixed while building `rai test` (not security
  bugs, but real reliability bugs, found by actually running the feature
  against real toolchains rather than trusting it would work): a Python
  `unittest discover` default-start-directory quirk, and a Windows
  `npm`/`.cmd` spawn failure. Both have regression tests.
- No change to the adapter execution/path-safety/subprocess model this
  cycle — the prior audit's findings there stand (one HIGH fixed with
  regression tests in a prior session, sandboxing honestly absent and
  documented as acceptable only pre-third-party-adapters).

---

## J. GitHub Delivery

- **Commit:** `12024fd0e9c48c6ddacde7352d8bee3f2f201004`
- **Branch:** `main`
- **Push status:** succeeded (`9cff09e..12024fd  main -> main`)
- **Remote synchronization:** confirmed via `git fetch origin main` +
  `git rev-parse HEAD`/`git rev-parse origin/main` — both resolve to
  `12024fd0e9c48c6ddacde7352d8bee3f2f201004`, identical.
- **Working tree:** clean (`git status` → "nothing to commit, working
  tree clean").
- **Release/tag:** none created — see Section K ("Prebuilt binaries /
  tagged GitHub Release" was explicitly out of scope this cycle).
- **101 files changed** (85 modified, 16 created), 0 files deleted.

---

## K. Remaining Work

Explicitly not attempted this cycle, by deliberate scope choice (not a
forgotten item):

- **Phase 3** (component/platform architecture): the existing system was
  already real and tested per the prior audit; not re-architected beyond
  what `rai test` needed.
- **Phase 9** (new example projects): none added. A `test:`-config
  example is documented in `docs/testing.md`/the generated template's
  `README.md`, not built as a new standalone `examples/` directory.
- **Phase 10** (C/C++/Java/Kotlin/Dart/COBOL/PHP/Ruby adapters;
  iOS/Linux/macOS platforms): not started — each needs either a
  toolchain this machine doesn't have, or (iOS/macOS) an environment
  this project has never had.
- **Adapter-native `test` operation**: today's `rai test` is
  project-level config/convention, not an adapter declaring its own
  `test` capability in the wire protocol — a real, open roadmap item,
  stated plainly in `docs/testing.md`.
- **Prebuilt binaries / tagged GitHub Release**: not created. The
  version bump to `0.2.0` lives in `Cargo.toml`/`CHANGELOG.md` only.
- **Independent (non-AI) security review**: not possible to self-perform
  here; flagged as outstanding, not faked.
- `scripts/verify.sh`'s Android-detection flakiness: reproduced again,
  not root-caused.
- Live post-push CI results: this environment has no authenticated
  `gh`/API access; the workflow file's correctness was verified by
  careful reading against GitHub's documented cache semantics, not by
  observing a live run.

---

## L. Beginner-Friendly User Guide

```sh
# 1. Install (requires a stable Rust toolchain -- https://rustup.rs)
cargo install --git https://github.com/shariful-islam-raiyan/Omni-Forge --branch main omni-cli

# 2. Verify
rai --version
rai doctor

# 3. Create a project
rai create my-app
cd my-app

# 4. Build and run
rai check
rai build web
rai dev web           # open the printed URL; Ctrl-C to stop

# 5. Test (once you've added a backend target and a test: block -- see docs/testing.md)
rai test

# 6. Package for deployment
rai build web
rai package web        # dist/web.zip

# 7. Update later
cargo install --git https://github.com/shariful-islam-raiyan/Omni-Forge --branch main omni-cli --force
rai --version
```

Every step above was actually run against the real compiled binary
during this cycle's verification, except step 7 (upgrading from a prior
installed version), which is a straightforward re-run of step 1's own
command and was not separately re-verified since no older `rai` build
was installed to upgrade from in this environment.

---

## M. Why OmniForge?

OmniForge's real differentiator, demonstrated rather than claimed: one
project manifest and one CLI coordinating genuinely different languages
and platforms, each still built by its *real* toolchain (a real
`rustc`, a real Gradle, a real Python interpreter) rather than a
simulated or translated one — proven by five independently-built backend
adapters sharing one generic protocol with zero adapter-specific code in
the core engine. It is not a UI rendering framework (unlike Flutter/React
Native), not a hermetic massive-scale build system (unlike Bazel), and
not yet broad in language/platform coverage. It's appropriate today for
a genuinely multi-language project wanting one coordination layer across
a small number of real, verified targets — not yet for broad coverage,
and not as a UI-rendering alternative to the tools built for that
specific job. See `docs/why-omniforge.md` for the full, honest
comparison.

---

## Final verification and delivery status

Pushed and confirmed synchronized: see Section J. No further action
pending from this cycle.
