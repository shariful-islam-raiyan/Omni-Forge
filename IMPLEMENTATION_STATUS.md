# OmniForge — Implementation Status

Maintained for session continuity across this continuous-execution
assignment. This file is a snapshot updated as milestones land — treat
`docs/roadmap.md` as the authoritative, item-by-item status source;
this file exists to make "what's done, what's next" visible without
reconstructing it from git log.

**Last updated:** 2026-12-01, after real dependency-vulnerability
scanning (`cargo audit` in CI, two real vulnerabilities fixed).

## Repository

- Path: `D:\Omni Forge`
- Branch: `main`
- Remote: `https://github.com/shariful-islam-raiyan/Omni-Forge.git` — in sync
- Working tree: clean after each committed milestone

## Local toolchain inventory (verified by direct probing, not assumed)

| Toolchain | Available | Notes |
|---|---|---|
| Rust / Cargo | Yes | 1.97.1, required for every target |
| Node.js / npm | Yes | v24.16.0 / 11.13.0 |
| Python | Yes, via `py` launcher | 3.14.0; bare `python`/`python3` are broken Store aliases on this machine |
| Android SDK/JDK/Gradle | Yes, via Android Studio's default install paths | Not on PATH directly; discovered by `omni-android-adapter`'s own toolchain detection |
| TypeScript (`tsc`) | No *global* install | Resolved on demand via an `npx`-equivalent (ADR 0013); real builds succeed anyway |
| Go | **Yes, installed this session** | `winget install --id GoLang.Go`, official publisher; 1.27.4; needs a fresh shell session's PATH, or explicit `PATH="$PATH:/c/Program Files/Go/bin"` in this one |
| Java/Gradle/GCC/Clang/MSVC (standalone, not via Android Studio) | No | Not on PATH |
| GnuCOBOL | No | Not installed |
| Xcode / macOS / iOS toolchain | N/A | This machine is Windows; genuinely cannot be verified here |
| GitHub CLI (`gh`) | **Yes, installed this session** | `winget install --id GitHub.cli`, official publisher; needs `gh auth login` (interactive, run by the user) before it's usable — see "CI investigation" below |

## Milestones completed this continuous-execution session

1. `node-backend` adapter (`21ed9fb`) — second out-of-process `backend`
   adapter; fixed a real Windows `\\?\`-path bug.
2. Parallel build scheduling (`65aeef3`) — `build.parallel: true` now
   genuinely builds independent targets on separate OS threads.
3. `typescript-backend` adapter (`ce3dbd0`) — real `tsc` type-checking;
   fixed a real Windows `.cmd`-spawn bug without using `shell: true`.
4. Implementation tracking files (`acc99fa`).
5. SEO foundations for `web-static` (`bab936d`) — real metadata,
   `robots.txt`, `sitemap.xml`, `omni seo check`/`report`.
6. Real adversarial security tests (`4154727`) — a confirmed real
   symlink-escape against `safe_join`, fixing an overclaiming doc
   comment; a zip-entry path-safety regression test.
7. CI matrix expansion (`aaae489`) — `macos-latest` added, Node.js added
   to the main gate. Configured, not yet observed to run.
8. `docs/testing.md` accuracy fix (`1e564f9`).
9. `omni adapter validate` (`a1bed80`) — real schema+conformance
   validation for any adapter manifest on disk, no registration needed.
10. `go-backend` adapter (`48df1de`) — real `go build` to a native
    executable, run directly. Go installed mid-session via `winget`.
    Found and fixed a second Windows env-propagation bug (`%LocalAppData%`).
11. `windows-desktop` adapter (`3d0411c`) — **the first non-web/backend/
    android target.** Real `rustc` → a real native PE32+ executable, run
    directly. New crate `omni-windows-adapter`. Found and fixed a real
    gap: `validate()` wasn't actually invoking the compiler.
12. **Real code-level fix for the symlink/junction escape** (new
    continuation session, commit pending) — `OutputDir::join` (the
    function every adapter actually calls before writing a build
    artifact), the dev server's request-path resolution, and `omni
    package`'s zip paths now go through a new
    `omni_core::paths::safe_join_resolving_symlinks`, which walks the path
    component-by-component and rejects the join if any already-existing
    component is a symlink (or Windows junction/reparse point) whose real
    target escapes the canonical root. Previously the module's own doc
    comment candidly stated this was unfixed; it no longer is. Verified
    with three new real adversarial tests — a genuine symlink escape
    (`output_dir_join_rejects_a_symlink_escape`), a genuine Windows
    directory-junction escape via `mklink /J`, which needs no elevation
    (`output_dir_join_rejects_a_windows_junction_escape`), and a
    same-root symlink that must still be allowed
    (`output_dir_join_allows_a_symlink_that_stays_inside_root`) — all
    three actually exercised the real escape/non-escape on this machine
    (no "skipping: elevation required" path was hit). `docs/security-
    model.md` and `docs/roadmap.md` updated to describe the fix
    precisely, including the honestly-stated residual TOCTOU risk that
    remains (same-privilege-level, not a privilege escalation).
13. **`rust-backend` adapter** (new continuation session, commit pending)
    — same architecture as `go-backend` (real `rustc` compiles to a real
    native executable, then that binary is executed directly, no
    interpreter involved), but needed **zero** new toolchain install and
    zero new CI configuration since `rustc` is already this entire
    project's own hard dependency. `validate` runs `rustc
    --emit=metadata` to a discarded temp path; `compile` runs `rustc -O
    -o <binary> <source>` for real. Proven genuine by a dedicated test:
    a real type error (a string literal assigned to an `i32`) fails the
    build with a genuine `rustc` diagnostic
    (`a_genuine_type_error_fails_both_validate_and_compile`). The
    component's own `.rs` source is deliberately dependency-free (single
    file, no `cargo`/`Cargo.toml`, hand-rolled JSON field reads instead of
    pulling in `serde_json`) — see
    [ADR 0017](docs/decisions/0017-rust-backend-adapter.md),
    `examples/hello-rust`, and 8 new tests in
    `crates/omni-cli/tests/rust_backend_adapter.rs`.
14. **CI investigation** (commit `ee3a514`) — used the GitHub REST API
    directly (`gh` wasn't installed yet) to discover that CI has
    genuinely been running on every push since at least `1e564f9`, and
    **failing** every time on `ubuntu-latest` and/or `macos-latest`'s
    shared test job — contradicting the prior "configured, not yet
    observed to run" framing. Installed `gh` CLI via `winget` for
    reliable future introspection (needs user-run `gh auth login`,
    pending). Added a temporary diagnostic step to `ci.yml` that surfaces
    the real failing test name via workflow-command annotations, since
    raw log access needs auth this environment doesn't have.
15. **Component outputs and sibling output references, plus a real
    event-attribute contract** (commit pending) — see ADR 0018. Outputs
    are a single `{{input_name}}` relabeling of a declared input,
    validated in `components.rs`. A composed sibling slot's `inputs` may
    reference another slot's output via `${slot.output}`, resolved in
    real topological order with cycle detection
    (`E-WEB-COMPOSE-OUTPUT-CYCLE`) and dangling-reference rejection
    (`E-WEB-COMPOSE-OUTPUT-NOT-FOUND`) — proven with a test whose slot
    names are chosen so alphabetical order would get the dependency
    backwards. Events (`interface.events`) become a real
    `data-omni-event="name"` attribute via `{{on:name}}` in a template,
    needing zero changes to `template.rs` — explicitly *not* wired to any
    runtime behavior, since this adapter has no JS execution engine.
    `examples/component-contracts-demo` proves both against the real
    compiled CLI.
16. **Real dependency vulnerability scanning** (commit pending) —
    installed `cargo-audit` locally and ran it for real against this
    project's own `Cargo.lock`: found `RUSTSEC-2026-0592` (a real `url`
    stack-overflow bug) and `RUSTSEC-2026-0486` (an unsound `rustix`
    function), both fixed by pinning to patched versions. Added a new,
    independent `dependency-audit` CI job running `cargo audit` on every
    push/PR, plus `permissions: contents: read` at the workflow level
    (least privilege — no job needs more). Two unmaintained-crate
    warnings (`chrono`, `unsafe-libyaml`) have no fix available and are
    documented as an accepted, tracked risk, not hidden.

See `CHANGELOG.md` for full per-milestone detail and `docs/decisions/`
(ADRs 0012–0018) for the design rationale behind each.

## CI investigation (in progress — hypothesis revised)

**This is a real, currently-open finding, not resolved yet.** The
unauthenticated GitHub REST API (via `WebFetch`; `curl` directly is
rate-limited from this sandbox's own shared outbound IP, and `WebFetch`
itself hit the same kind of limit once and recovered after a wait) shows
`.github/workflows/ci.yml`'s shared `fmt, clippy, test, build` job has
failed its "Unit + integration tests" step on **every run checked since
commit `1e564f9`** — but **not the same OS each time**: `ubuntu-latest`
failed for `1e564f9`/`30e3b16`, `macos-latest` failed for `d3f23e7`, and
`windows-latest` failed for both `ee3a514` and `31f6fe4`. This machine's
own local `cargo test --workspace` has passed 208/208 on every single
run this session, on Windows — the same OS that failed twice on CI. **No
single OS is consistently broken; the failure moves around.** That
points away from a deterministic platform-specific code bug and toward
CI-runner-specific flakiness (resource contention, OOM, or disk pressure
on a shared GitHub-hosted runner during `cargo test --workspace`'s
compile step for this many-crate workspace), though this is not yet
confirmed.

A first diagnostic (commit `ee3a514`, pattern-matching for a cargo-test
`failures:` section or a `panicked at` line) found **nothing** in either
of the two `windows-latest` failures it ran against — zero `::error::`
annotations beyond GitHub's own generic exit-code one. That absence is
itself informative: a genuine failing *test* almost always produces one
of those two shapes, so finding neither suggests the real failure
happens **before the test harness even starts** — a compile error, a
linker error, an out-of-memory kill, or a disk-space error during
`cargo test --workspace`'s build step. A second, broadened diagnostic
(commit `4f26ad6`) replaces the pattern match with an unconditional dump
of the last 60 log lines as `::error::` annotations on any failure,
regardless of shape — pushed, not yet observed (this project's own
`WebFetch`-based API access is rate-limited again as of this update).

`gh` CLI was installed (`winget install --id GitHub.cli`) for reliable
future access once the user completes `gh auth login` (asked, still
pending at last check).

**Every prior "Windows verified; macOS/Linux unverified" claim in this
project's documentation still needs re-reading in light of this** — even
under the revised flakiness hypothesis, "Windows verified" itself is now
in question, since `windows-latest` CI has failed twice while this local
Windows machine has never failed once; the honest read is "this exact
machine's local run is reliable; CI's hosted runners, on any OS, are
not" until the real cause is confirmed.

## Test baseline

`cargo test --workspace`: **208 passing, 0 failed** (5 new tests in
`omni-web-adapter` + 4 new in `omni-core` from component outputs/events
above; 199 before it, from the `rust-backend` adapter; 191 before that,
from the symlink/junction fix; 188 before that, which itself grew from
138 at the start of the prior session). `cargo fmt --all -- --check` and
`cargo clippy --workspace --all-targets --all-features -- -D warnings`:
clean on this machine (Windows) — **but see "CI investigation" above: a
clean local Windows run is not evidence this suite passes on Linux/macOS,
and there is now direct evidence it does not.** `bash scripts/verify.sh`:
passes end to end on this machine, including real builds of every
example (`hello-web` + `omni seo check`, `hello-backend`, `hello-node`,
`hello-typescript`, `hello-go`, `hello-rust`, `hello-windows`,
`hello-fullstack`, `component-contracts-demo`, and `navbar-demo`;
`hello-android` was skipped by `verify.sh` itself this session — "omni
doctor reports the android-gradle toolchain is not available" in this
particular shell session, an environment-detection difference from the
Bash-tool shell used this session vs. the PowerShell session the Android
adapter was originally verified in, not a regression in the adapter).

## Adapters now real and tested (8 total, 3 architectural styles)

| Adapter | Target | Style | Real toolchain |
|---|---|---|---|
| `web-static` | `web` | in-process | none |
| `python-backend` | `backend` | out-of-process | Python 3 |
| `node-backend` | `backend` | out-of-process | Node.js |
| `typescript-backend` | `backend` | out-of-process | Node.js + `tsc` |
| `android-gradle` | `android` | in-process, shells out | Gradle/SDK/JDK |
| `go-backend` | `backend` | out-of-process, compiles to native | Go |
| `rust-backend` | `backend` | out-of-process, compiles to native | `rustc` (project's own hard dependency) |
| `windows-desktop` | `windows` | in-process, shells out, compiles to native | `rustc` |

## What is genuinely NOT done (see `IMPLEMENTATION_BLOCKERS.md` for why)

- C, C++, Java, Kotlin, Dart, Swift, COBOL adapters:
  not started — need toolchains not present on this machine.
- iOS, Linux desktop, macOS desktop adapters: not started — need an OS
  this machine does not have, not merely a missing install.
- Adapter SDK as a separate scaffolded crate/`omni adapter create`
  (project *generation*, as opposed to `omni adapter validate`'s
  validation, which is done): not started.
- A real GUI surface for `windows-desktop` (a Win32 message box or
  window): architecturally compatible, not attempted — see ADR 0016.
- Component system: outputs + sibling output references + events are now
  Implemented (see ADR 0018 above). Multiple-implementation selection per
  target remains Blocked (pre-existing, unchanged — needs a format
  decision); reusable *versioned* component registries/distribution and a
  generic component test runner remain Planned, not attempted.
- Linux/macOS-specific CI jobs actually exercising the Android/desktop
  story beyond the matrix expansion already done: not started. **Worse
  than "not started": the shared CI gate is actively failing on
  non-Windows runners — see "CI investigation" above.**

## Next concrete task

**Finish the CI investigation**: once `gh auth login` is complete (or the
public API's rate limit resets), fetch the diagnostic run's annotations
(commit `ee3a514`) to find the actual failing test name on
ubuntu-latest/macos-latest, fix it for real, revert the temporary
diagnostic step, and re-verify. This is now higher priority than
additional language/platform adapters (which remain blocked on
toolchains/OSes this machine doesn't have — see
`IMPLEMENTATION_BLOCKERS.md`) because a genuinely broken non-Windows CI
gate undermines every "Windows verified; macOS/Linux unverified" claim
already made.
