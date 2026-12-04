# Security model

This document states plainly what is and isn't implemented. Overclaiming
here is exactly the failure mode the brief this project was built against
warns against, so: nothing below is aspirational.

## Threat model

OmniForge, as shipped, runs as the `rai` CLI process plus, per build, at
most one short-lived child process per out-of-process adapter it invokes
(today: `python-backend` and `node-backend`, each spawned once per
`validate`/`compile` call,
and — a different style, see below — `android-gradle`'s real Gradle
invocation during `compile()`) — operating on a project directory the
invoking user already controls. `rai build`/`rai check` never leave a
process running afterward. `rai dev` is the one exception: for the
duration it runs, it may additionally supervise a real, long-lived child
process (a `dev`-capable adapter's backend dev server) and/or a static
file server, both bound to `127.0.0.1` only. The things worth defending
against today are:

1. A malformed or malicious `omni.yaml`/`component.yaml`/app-manifest
   trying to make OmniForge read or write outside the project directory.
2. A component template trying to inject unescaped HTML/script content
   into generated output via a crafted input value.
3. `rai clean` being pointed at the wrong directory and deleting
   something it shouldn't.
4. The dev server being asked for a path outside its serve root.
5. An out-of-process adapter's child process hanging, crashing, returning
   garbage, or claiming to have written files it didn't actually write.
6. An adapter child process inheriting more of the parent's environment
   or privileges than it needs.
7. `rai dev`'s long-lived child process outliving the `rai` process
   that started it (a leaked/orphaned server after Ctrl-C, a crash, or a
   panic).
8. `android-gradle`'s real Gradle invocation, which (unlike every other
   adapter here) can perform real network access on a cold cache to
   resolve the Android Gradle Plugin/Kotlin Gradle Plugin, hanging or
   misbehaving.

## What's implemented

- **Path containment** (`omni_core::paths::safe_join`,
  `safe_join_resolving_symlinks`, `OutputDir`). Every configurable path
  (`components.directory`, `build.output`, a target's `entry`, a
  component implementation's `source`, the dev server's requested URL
  path) rejects absolute paths outright and walks `..` components
  manually, refusing any traversal that would leave the trusted base —
  tested in `crates/omni-core/src/paths.rs` (`rejects_absolute_paths`,
  `rejects_parent_escape`, plus a test that *internal* `..` which stays
  inside the base is still allowed, since that's not a security issue).
  `OutputDir::resolve` additionally canonicalizes both the target and the
  project root and verifies containment with the *canonical* paths before
  the output directory is ever used.
  **Every real write goes further than that.** `OutputDir::join` — the
  function every adapter (`web-static`, `windows-desktop`,
  `android-gradle`, every `ProcessAdapter`-based backend) actually calls
  before writing a build artifact — and the dev server's per-request path
  resolution both go through `safe_join_resolving_symlinks`, which walks
  the path one component at a time and, for each component that already
  exists on disk, checks whether it is a symlink (or, on Windows, any
  other reparse point, including a directory junction created with
  `mklink /J` — which needs no elevation) whose real target lies outside
  the canonical root, rejecting the join if so. This closes the gap
  described below under "What's explicitly NOT implemented" as it stood
  before this fix: a symlink/junction planted inside an output directory
  — by an earlier malicious write, or shipped inside a malicious component
  or third-party adapter output — is now detected and rejected on every
  subsequent write through it, not just missed. Verified with real,
  environment-permitting adversarial tests, not mocks:
  `output_dir_join_rejects_a_symlink_escape` creates a real symlink and
  confirms the join is rejected (previously it would have been accepted
  and the write would have landed outside the root — see
  `safe_join_does_not_resolve_a_pre_existing_symlink_inside_base`, which
  still demonstrates that plain, lexical-only `safe_join` has this gap by
  design);
  `output_dir_join_rejects_a_windows_junction_escape` does the same with a
  real `mklink /J` junction, the realistic *unprivileged* Windows escape
  vector; `output_dir_join_allows_a_symlink_that_stays_inside_root`
  confirms the fix doesn't reject ordinary internal symlinked structure.
  All three ran for real on this project's own development machine (no
  "skipped: elevation required" path was hit).
  `rai package`'s zip-target and zip-destination paths use
  `safe_join_resolving_symlinks` for the same reason. `rai clean` was
  already safe: `OutputDir::remove_all` re-verifies canonical containment
  at delete time, not just at resolve time, and separately refuses to
  delete the project root itself.
  **Residual risk, stated precisely:** this is not a complete fix for
  every theoretical race — a filesystem component could in principle be
  swapped for a symlink in the gap between this check and the caller's
  subsequent `fs::write`/`fs::create_dir_all` (TOCTOU). Closing that fully
  needs OS-level `openat`/`O_NOFOLLOW`-style resolution this project does
  not implement. This remains a narrow, same-privilege-level risk — an
  attacker who can win that race already has your own file-write access,
  not a privilege escalation.
  The Python adapter re-implements the same containment check itself
  (`is_within()` in `adapters/python-backend/adapter.py`, using
  `os.path.realpath` + `os.path.commonpath`) as defense in depth — tested
  directly in `crates/omni-cli/tests/python_backend_adapter.rs::
  unsafe_component_source_path_is_rejected`.
- **Safe cleanup, with a bounded retry for a real Windows flake.** `rai
  clean` only ever calls `OutputDir::remove_all`, which re-verifies
  canonical containment at delete time (not just at resolve time) and
  explicitly refuses to delete the project root itself
  (`output_dir_refuses_to_delete_project_root` test). Deleting the
  directory itself retries briefly on failure
  (`remove_dir_all_with_retry`) because a file written moments earlier
  (e.g. a materialized adapter script) can be transiently locked by
  real-time antivirus scanning on Windows — observed directly while
  building the `python-backend` adapter, not a hypothetical.
- **No code execution in `web-static` rendering.** Component rendering
  (`crates/omni-web-adapter/src/template.rs`) only substitutes declared
  `{{field}}` placeholders and HTML-escapes every value — see
  [decisions/0003-template-only-rendering.md](decisions/0003-template-only-rendering.md).
  There is no `eval`, no shell-out, no embedded interpreter. Component
  **composition** (`composes` in `component.yaml`,
  [ADR 0010](decisions/0010-component-composition-via-slots.md)) is the
  one addition to this since ADR 0003: a component may embed another
  component's output as a placeholder's value. This does not add code
  execution or a new unescaped-input path — a composed slot's value is
  always this exact same renderer's own output on a component the
  resolver's dependency graph already resolved, never a raw string from
  outside the system, and a composition "cycle" is enforced to be a
  dependency cycle (same detector, same `E-RESOLVE-CYCLE`), not a new
  unbounded-recursion risk.
- **Dev server path safety.** `crates/omni-cli/src/http.rs` canonicalizes
  its serve root once at startup and resolves every request path through
  `safe_join_resolving_symlinks` against it; a path that would escape —
  lexically, or via a symlink/junction planted inside the served
  directory — gets `400`, not the file.
- **Safe out-of-process adapter invocation**
  (`crates/omni-adapter-api/src/process.rs`), used for `python-backend`:
  - **No shell.** Every spawn is `Command::new(executable).arg(script)` —
    an explicit executable and an explicit argument array, never a
    constructed shell string.
  - **Controlled working directory.** Always the already-validated
    project root.
  - **Controlled environment.** `.env_clear()` then a fixed allowlist
    (`PATH`, `SystemRoot`, `SystemDrive`, `TEMP`, `TMP`, `HOME`,
    `USERPROFILE`, `LocalAppData`, `OMNIFORGE_TSC_PATH`) — never the
    parent's full environment, never secrets
    (`controlled_env_never_leaks_arbitrary_variables` test).
    `OMNIFORGE_TSC_PATH` is the newest addition: a non-secret filesystem
    path `typescript-backend`'s adapter can optionally use instead of its
    own PATH/npm-root discovery heuristics, added after those heuristics
    proved unreliable on a real CI runner (see `CHANGELOG.md`'s CI
    investigation entries) — still independently verified
    (`tscActuallyCompiles`) before being trusted, the same as every other
    toolchain-discovery candidate.
  - **Enforced timeout.** The parent polls with `try_wait()` and calls
    `Child::kill()` past the deadline
    (`execute_times_out_on_a_hanging_process` test) — a hung or
    misbehaving adapter process cannot block a build indefinitely.
  - **Every protocol violation is a `Diagnostic`, not a panic or an
    assumed success**: empty response, malformed JSON, wrong protocol
    version, mismatched request id, an artifact path that resolves
    outside the output directory. Each has its own error code and its
    own test (`crates/omni-adapter-api/src/process.rs::tests`).
  - **Toolchain resolution has no silent failure mode.** A missing
    interpreter is `E-ADAPTER-TOOLCHAIN-MISSING`, naming every candidate
    tried, never a quietly-empty build.
- **Artifacts are re-verified, not trusted on an adapter's say-so.** After
  *any* adapter (in- or out-of-process) reports success, the orchestrator
  re-reads every claimed artifact from disk and hashes it
  (`orchestrator::artifact_record`); a claimed artifact that can't be
  re-read fails the whole target (`E-BUILD-ARTIFACT-VERIFY`).
- **No secrets in output.** Build reports, caches, and logs contain only
  file paths, sizes, SHA-256 hashes, and diagnostic text derived from
  project files — never environment variables or arbitrary process
  output. `rai doctor`/`adapter list` only print adapter-declared tool
  names and their own `--version` output, nothing else from the
  environment.
- **Deterministic, pinned dependencies.** `Cargo.lock` is committed; CI
  builds against the locked versions.
- **No implicit adapter execution.** Only adapters
  `crates/omni-cli/src/registry.rs` explicitly constructs ever run —
  today `web-static` (in-process) and `python-backend`/`node-backend`
  (out-of-process, but still scripts embedded in this binary at compile
  time, not discovered on disk or downloaded). Discovering an `adapter.yaml` on
  disk never, by itself, causes anything to be executed — see
  [ADR 0002](decisions/0002-in-process-adapters.md) and
  [ADR 0005](decisions/0005-out-of-process-python-backend.md).

## Real external tool invocation (`android-gradle`)

`android-gradle`'s `compile()` genuinely invokes a real, locally-discovered
Gradle (see [ADR 0011](decisions/0011-android-gradle-adapter.md)) via a
new, generic primitive —
`omni_adapter_api::process::run_tool`/`controlled_env_with` — reviewed
against the same checklist as `process.rs`/`devserver.rs`:

- **No shell** — `Command::new(gradle_exe).args(["assembleDebug",
  "--no-daemon"])` only; no constructed shell string, no `--project-dir`
  argument either (see ADR 0011 for why that specific argument was
  avoided on Windows).
- **Controlled environment** — `controlled_env_with` is the same
  `controlled_env()` allowlist plus exactly `JAVA_HOME`/`ANDROID_HOME`/
  `ANDROID_SDK_ROOT`, set to the paths this adapter's own toolchain
  discovery found — never the parent's full environment, never secrets.
- **Controlled working directory** — a scratch directory under this
  project's own `.omniforge/android-build/<target>/`, not a path derived
  from any build input.
- **Bounded timeout** — 10 minutes, generous because a cold Android
  Gradle Plugin/Kotlin plugin resolution genuinely can take a few
  minutes, but still enforced via the same poll-then-kill pattern
  `process::execute` uses, so a hung Gradle daemon cannot block a build
  indefinitely.
- **Artifact re-verification** — a claimed-successful Gradle exit is not
  trusted alone: the produced APK is opened as a real zip archive and
  checked for a nonempty `AndroidManifest.xml` entry before being copied
  into `dist/` and reported as a build success.

This is the same trust boundary as `python-backend`: Gradle, the Android
Gradle Plugin, and the Kotlin Gradle Plugin all run with the same
privileges as the `rai` CLI itself. No sandboxing beyond
argv/environment/working-directory/timeout control exists here either.
Unlike `python-backend`'s script (embedded in this repository), Gradle
and its plugins are **not** embedded — they are resolved from Google's/
Maven Central's real package repositories the first time a version isn't
already cached, which means (unlike every other adapter in this project)
`android-gradle` can, on a cold cache, perform real network access during
a build. This is disclosed here explicitly rather than left implicit.

## `rai dev`'s long-lived process management (production, not test-only)

`crates/omni-adapter-api/src/devserver.rs::ManagedProcess` is what `rai
dev` uses to start and stop a real, long-lived backend dev server (see
[dev-workflow.md](dev-workflow.md) and
[ADR 0009](decisions/0009-unified-dev-process-lifecycle.md)). It was
promoted from what was originally a test-only harness
(`crates/omni-cli/tests/support/mod.rs`, which now delegates to it), and
is reviewed against the same checklist as `process.rs`:

- **No shell** — `Command::new(exe).args(..)` only.
- **Controlled environment** — reuses
  `omni_adapter_api::process::controlled_env()`, the exact same allowlist
  `process.rs` uses; never the parent's full environment, never secrets.
- **Path safety** — the entry script/config paths come from the build's
  own already-verified artifact list and output directory, not
  user-suppliable strings.
- **Bounded startup wait** — a readiness-line read has an explicit
  timeout (`E-DEVSERVER-READY-TIMEOUT`); nothing here can hang `rai dev`'s
  startup.
- **Real cleanup, with a real attempt at graceful shutdown.** `stop(grace)`
  sends a platform-appropriate graceful signal first — `SIGTERM` on Unix
  (`libc::kill`), `CTRL_BREAK_EVENT` on Windows (`GenerateConsoleCtrlEvent`,
  targeted at the child's own process group via `CREATE_NEW_PROCESS_GROUP`
  so it cannot affect the `rai` process itself or its console) — waits up
  to the configured grace period, then falls back to a hard kill
  (`SIGKILL`/`TerminateProcess`). `Drop` always hard-kills and reaps if the
  process is somehow still alive, so a panic in `omni-cli` can't leak an
  orphan server process. Verified for real on both the Unix graceful path
  (a script that installs `SIGTERM`→exit cleanly stops gracefully; one
  that ignores it is hard-killed within the bound) and the Windows path
  (same two outcomes, using `CTRL_BREAK_EVENT` instead — see
  `crates/omni-adapter-api/src/devserver.rs`'s unit tests), and once more
  end-to-end against the real compiled `rai` binary with a genuine OS
  `CTRL_BREAK_EVENT` delivered from outside the process.

This is **process isolation, not a security sandbox** — same statement as
below for `python-backend` itself, and for the same reason: the script
being started is this repository's own reviewed example code (or a
project's own backend component), not third-party input.

## `rai test`'s trust model

`rai test` (see [testing.md](testing.md)) runs either an explicit
`test.targets.<name>.command` from `omni.yaml`, or a documented,
convention-detected command (`cargo test`, `go test`, `npm test`,
`pytest`/`unittest`). Worth stating plainly: **this is the project's own
configuration, run with the project's own ambient toolchain, exactly as
a developer would type it by hand** — the same trust level as any build
tool reading a `Makefile`, an `npm` `scripts` block, or a `Cargo.toml`
build script. `rai test` does not sandbox, restrict, or sanitize the
configured command in any way beyond the same primitives every other
external tool invocation in this project uses:

- **No shell** — `run_tool` (`omni_adapter_api::process::run_tool`)
  spawns `Command::new(command[0]).args(&command[1..])` directly; the
  command array from `omni.yaml` is never concatenated into a string a
  shell would reparse.
- **Controlled environment** — `controlled_env()`, same allowlist as
  every other subprocess in this project; no secrets, no arbitrary
  inherited variables.
- **Path-safe `cwd`** — an explicit `test.targets.<name>.cwd` is
  resolved via `omni_core::paths::safe_join` against the project root
  before use; it cannot escape the project directory via `..` or an
  absolute path.
- **Enforced timeout** — the same kill-on-timeout behavior as every
  other `run_tool` caller.

What this does **not** do, and is not intended to: prevent a project's
own `omni.yaml` from naming an arbitrary executable. That is not a
vulnerability in the usual sense — anyone who can edit `omni.yaml` can
already edit the project's own source and run anything they want on
their own machine — but it is worth being explicit that `rai test` grants
no additional privilege and provides no isolation from the project
owner's own configuration, the same way `npm test`/`cargo test` don't
sandbox a `package.json`/`Cargo.toml`'s own scripts either.

## What's explicitly NOT implemented (don't assume otherwise)

- **Plain `safe_join` is still purely lexical by design** — it never calls
  `fs::canonicalize` and does not itself detect a pre-existing symlink
  placed inside `base`
  (`safe_join_does_not_resolve_a_pre_existing_symlink_inside_base` still
  demonstrates this directly). This is intentional: `safe_join` is used in
  places where `base` isn't guaranteed to exist or be canonical yet (e.g.
  computing the output path *before* `OutputDir::resolve` creates it).
  **This is no longer the function real writes go through.** Every actual
  write (`OutputDir::join`, `rai package`, the dev server) now goes
  through `safe_join_resolving_symlinks`, described above, which does
  consult the filesystem and does reject the escape — see that section for
  the real adversarial tests proving it. Fixed in code, not just in
  documentation; the previous version of this document described the gap
  without closing it, which has now been corrected.
- **No sandboxing of adapter child processes.** `python-backend`'s child
  process (and `android-gradle`'s real Gradle invocation, and everything
  Gradle itself spawns/downloads during a build) runs with the same user
  privileges as the `rai` CLI itself — argv/env/cwd control and a
  timeout, but no seccomp, no container, no capability drop. This is
  honest because every adapter that exists is one this repository ships
  and reviews, not third-party code (see below) — but it means a process
  boundary alone is not being sold as a security boundary here. For
  `android-gradle` specifically, this extends to Gradle's own plugin
  resolution: the Android Gradle Plugin and Kotlin Gradle Plugin are
  fetched from Google's/Maven Central's real repositories (not reviewed
  or pinned by hash in this repository beyond a version number), exactly
  the same trust model as running `gradle build` yourself would have.
- **No trust/enablement policy for third-party adapters.** Nothing in
  OmniForge today can load or run an adapter this repository didn't ship.
  See `docs/adapter-protocol.md`'s "Trust and enablement policy" section
  for the planned design once that becomes relevant.
- **`omni.yaml`'s `security.audit_dependencies` config field isn't wired
  to anything the CLI itself runs** — it's stored and schema-validated,
  not read to conditionally trigger a check. A real audit does run in CI
  (see "Supply-chain security" below) against this repository's own
  dependencies; a future adapter's own dependencies (`python-backend`
  currently has none, being stdlib-only) would need a per-language
  equivalent this milestone didn't add.
- **No artifact signing.** Build reports include SHA-256 hashes for
  integrity *comparison*, not cryptographic signing/provenance.
- **No secret-scanning of user content.** If a user's own
  `component.yaml`/template/backend script contains a secret, OmniForge
  will happily render or run it — this tool does not try to detect
  secrets in a user's own source, the same way a compiler doesn't.
- **The backend adapter's captured output is not sandboxed from the
  component script's perspective.** `python-backend` runs the component's
  own script with the same controlled environment and the project root as
  cwd — appropriate for "a small backend application a developer wrote
  and is building with OmniForge," not for running arbitrary/untrusted
  scripts. This is the same trust boundary as running `python
  my_script.py` yourself; OmniForge does not add isolation beyond it.

## Supply-chain security

- **Dependency vulnerability scanning, real and CI-enforced.**
  `.github/workflows/ci.yml`'s `dependency-audit` job runs `cargo audit`
  (the RustSec project's own tool, installed fresh each run) against the
  committed `Cargo.lock` on every push and PR — a separate job from the
  main test gate, so a new advisory landing is a visible, real CI result
  rather than something nobody runs. This found and fixed two real
  issues this session, not hypothetical ones: `RUSTSEC-2026-0592` (a
  stack overflow in `url`'s `Url::origin()` on nested `blob:` URLs,
  fixed by pinning to the patched `2.5.9`) and `RUSTSEC-2026-0486` (an
  unsound `rustix` xattr function, fixed the same way, pinned to
  `1.1.6`). Two separate findings are unmaintained-crate *warnings*, not
  vulnerabilities with a fix to apply — `chrono` (this project's own
  direct dependency) and `unsafe-libyaml` (a transitive dependency of
  `serde_yaml`) are both flagged by RustSec as unmaintained with no
  patched version to upgrade to. These are accepted, tracked risks
  (`docs/roadmap.md`), not silently suppressed: replacing either is a
  real migration (a different date/time crate; a different YAML parser
  or waiting for `serde_yaml`'s ecosystem to move) outside this
  milestone's scope.
- **Lockfile verification.** `Cargo.lock` is committed and every CI job
  builds against exactly the locked versions (no job runs with `cargo
  update` first) — a dependency can't silently change between a
  developer's machine and CI.
- **Checksums.** Cargo's own registry index checksums (SHA-256, recorded
  in `Cargo.lock`) are verified by `cargo` itself on every fetch; this
  project adds nothing on top of that today.
- **SBOM generation**: not implemented. `cargo audit`'s own advisory
  database check above is a real, running alternative that catches the
  same class of problem (a known-vulnerable dependency) without needing
  a separate SBOM artifact — but if a consumer specifically needs an SBOM
  document, that's a distinct, unimplemented ask (e.g. `cargo cyclonedx`
  or `cargo sbom`), tracked as Planned, not claimed to exist.
- **Dependency confusion**: not a realistic risk for this project today
  — every dependency resolves from crates.io's public registry via the
  committed lockfile; there is no private registry, no scoped package
  name a typosquat could shadow, and no install-time script execution
  this project's own build relies on.
- **Secret redaction in CI**: GitHub Actions redacts any value it
  recognizes as a registered secret from logs automatically; this
  project's workflows declare no secrets at all (every toolchain install
  is a public, unauthenticated action/download), so there is nothing to
  leak in the first place — consistent with `controlled_env()`'s
  no-secrets stance for subprocess invocation described above.
- **Least-privilege GitHub Actions permissions.** `ci.yml` declares
  `permissions: contents: read` at the workflow level (inherited by
  every job unless a job overrides it, and none currently need to): the
  default `GITHUB_TOKEN` these jobs get can read the repository and
  nothing else — no job here pushes code, creates a release, or
  comments on a PR, so no job needs more.
- **`persist-credentials: false` on every `actions/checkout` step.** The
  default `actions/checkout` behavior writes the job's `GITHUB_TOKEN`
  into the local git config so later `git` commands can use it; no step
  in this workflow runs `git push`/`git fetch` against an authenticated
  remote, so that credential has no legitimate use here and is now
  disabled outright — one fewer thing a compromised build step (a
  malicious transitive dependency's build script, for instance) could
  exfiltrate.
- **CI cache-poisoning mitigation (GitHub Actions `actions/cache`).**
  Every job that caches `~/.cargo/registry`/`~/.cargo/git`/`target`
  (keyed by `${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}`)
  previously used the combined `actions/cache@v4` action, which both
  restores *and saves* on every run — including a run triggered by a
  `pull_request`. That is a real, documented risk class (GitHub's own
  `actions/cache` documentation warns about it directly): a pull request
  — including from a fork, which gets no secrets but still gets to run
  this workflow — could populate a cache entry for a `Cargo.lock` hash
  the base branch has never cached, and a later trusted run on `main`
  with that same lockfile would then restore whatever the PR run put
  there. This project carries no secrets in its environment and the
  cached paths hold only compiled build artifacts, not credentials, so
  the practical blast radius was already LOW (tampering with this
  project's own non-secret build output, not secret exfiltration) — but
  it was a real gap, not merely theoretical, and is now closed at the
  workflow level rather than left as an accepted risk: every job now uses
  `actions/cache/restore@v4` unconditionally (any run, including a fork
  PR, may only ever *read* a cache) and a separate
  `actions/cache/save@v4` step gated to
  `if: github.event_name == 'push' && github.ref == 'refs/heads/main'`
  (only a trusted push to the default branch may ever *write* one). A
  pull request — trusted or not — can no longer influence what a later
  `main` run restores.

## Reporting

See [SECURITY.md](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/SECURITY.md).
