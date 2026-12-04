# 39. Debugging, troubleshooting, and CI workflows

## Purpose and expected outcome

Know where to look first when something fails — a build, a test, or a
CI run — and understand exactly what this project's own CI actually
checks.

## Prerequisites

- [16. Project validation and diagnostics](16-project-validation-and-diagnostics.md)

## The `E-...` diagnostic code system

Every error OmniForge prints carries a stable code. A few of the most
common, drawn directly from [docs/troubleshooting.md](../troubleshooting.md)
(see that file for the complete table):

| Code | Meaning |
|---|---|
| `E-PROJECT-NOT-FOUND` | No `omni.yaml` in the current directory or any parent. |
| `E-SCHEMA-PROJECT` | `omni.yaml` failed JSON Schema validation — the message includes the failing JSON pointer. |
| `E-RESOLVE-NO-IMPLEMENTATION` | A component has no `implementations.<target>` entry — the message lists which targets it *does* support. |
| `E-ADAPTER-TOOLCHAIN-MISSING` | None of an adapter's launcher candidates could be started — run `rai doctor`. |
| `E-ADAPTER-TIMEOUT` | The adapter process didn't respond within its timeout and was killed. |
| `E-BUILD-ADAPTER-UNAVAILABLE` | The configured adapter isn't compiled into this CLI — check `rai adapter list`. |

Always start with `rai check` (fast, offline where possible) and `rai
doctor` (real toolchain probing) before digging further — most
configuration and toolchain problems surface there before a full build.

## Debugging a build failure

1. Run `rai check --target <name> --json` for structured diagnostics.
2. Run `rai doctor` to confirm the adapter's toolchain requirements are
   actually met on your machine.
3. For an out-of-process adapter (`python-backend`, `node-backend`,
   etc.), the diagnostic's explanation includes the real script's
   stderr tail — read it like any other interpreter error.
4. For `android-gradle`, a build failure's diagnostic includes Gradle's
   own real stdout/stderr tail — read it like any other Gradle/AGP/
   Kotlin error, not an OmniForge-specific one.

## What this project's own CI actually checks

`.github/workflows/ci.yml` has four real jobs:

| Job | What it does |
|---|---|
| `test` | `fmt`, `clippy -D warnings`, `cargo test --workspace`, then builds the release CLI and runs it against every real example (web, backend, node-backend, typescript-backend, go-backend, java-backend, rust-backend, windows-desktop, the GUI example, hello-fullstack, component-contracts-demo, navbar-demo) — across a **3-OS matrix** (`ubuntu-latest`, `windows-latest`, `macos-latest`), deliberately run with `fail-fast: false` so one OS's failure never silently masks another's — this project's own CI history found three different real bugs across the three OSes that `fail-fast: true` had been hiding. |
| `browser-e2e` | The real-browser Playwright suite against a real `rai dev` process (`hello-fullstack`). |
| `android` | The real Gradle→APK build (isolated so a toolchain-availability issue here never blocks the core Rust gate). |
| `dependency-audit` | `cargo audit` against the committed `Cargo.lock` — a real vulnerability scan, not advisory-only. |

If your change doesn't touch Android or the browser suite, the `test`
job's 3-OS matrix is almost always where a real problem surfaces first
— and because of `fail-fast: false`, check *all three* OS results, not
just the first one that reports.

## Local equivalents of CI's checks

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --no-fail-fast
bash scripts/verify.sh   # all of the above, plus end-to-end builds of the examples
```

## Common errors

- **A test passes locally but fails in CI on a different OS** — check
  whether it depends on a `PATH`-dependent toolchain alias
  (`python3`/`python`/`py`) or an OS-specific default install path; see
  [38. Writing tests for an adapter or feature](38-writing-tests-for-an-adapter-or-feature.md)'s
  deterministic-bogus-candidate pattern.
- **CI's `test` job shows one OS failed but the others look fine** —
  with `fail-fast: false`, each OS's result is independent; don't
  assume a green checkmark on one OS implies the others passed.

## Related tutorials

- [16. Project validation and diagnostics](16-project-validation-and-diagnostics.md)
- [38. Writing tests for an adapter or feature](38-writing-tests-for-an-adapter-or-feature.md)
- [docs/DEBUGGING_GUIDE.md](../DEBUGGING_GUIDE.md) — the deeper developer-guide version of this tutorial.
- [docs/troubleshooting.md](../troubleshooting.md) — the complete `E-...` code reference.
