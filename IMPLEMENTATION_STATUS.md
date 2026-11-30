# OmniForge — Implementation Status

Maintained for session continuity across this continuous-execution
assignment. This file is a snapshot updated as milestones land — treat
`docs/roadmap.md` as the authoritative, item-by-item status source;
this file exists to make "what's done, what's next" visible without
reconstructing it from git log.

**Last updated:** 2026-11-30, after the `rust-backend` adapter.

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

See `CHANGELOG.md` for full per-milestone detail and `docs/decisions/`
(ADRs 0012–0017) for the design rationale behind each.

## Test baseline

`cargo test --workspace`: **199 passing, 0 failed** (8 new tests from the
`rust-backend` adapter above; 191 before it, from the symlink/junction
fix; 188 before that, which itself grew from 138 at the start of the
prior session). `cargo fmt --all -- --check` and `cargo clippy
--workspace --all-targets --all-features -- -D warnings`: clean. `bash
scripts/verify.sh`: passes end to end, including real builds of every
example (`hello-web` + `omni seo check`, `hello-backend`, `hello-node`,
`hello-typescript`, `hello-go`, `hello-rust`, `hello-windows`,
`hello-fullstack`, and `navbar-demo`; `hello-android` was skipped by
`verify.sh` itself this run — "omni doctor reports the android-gradle
toolchain is not available" in this particular shell session, an
environment-detection difference from the Bash-tool shell used this
session vs. the PowerShell session the Android adapter was originally
verified in, not a regression in the adapter).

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
- Component system advanced features (typed outputs actually consumed
  across components, event contracts, multiple-implementation
  selection): still Partial, unchanged this session — deliberately not
  attempted without being able to validate a new syntax/semantics design
  against user intent first.
- Linux/macOS-specific CI jobs actually exercising the Android/desktop
  story beyond the matrix expansion already done: not started.

## Next concrete task

No single next task is queued — the highest-value remaining work
(additional language/platform adapters) is blocked on toolchains/OSes
this machine doesn't have. See `IMPLEMENTATION_BLOCKERS.md`'s "what would
unblock each" column for the concrete next step per item.
