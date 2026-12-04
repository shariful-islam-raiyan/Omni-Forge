# Debugging guide

Practical steps for figuring out why a build, test, or `rai` invocation
isn't doing what you expect — both as a user of `rai` and as a
contributor working on OmniForge's own source.

## 1. Start with the diagnostic code

Every error OmniForge prints carries a stable `E-...` code, and most
include a concrete suggestion. [docs/troubleshooting.md](troubleshooting.md)
is the reference table for the common ones (`E-PROJECT-*`,
`E-RESOLVE-*`, `E-ADAPTER-*`, `E-WEB-*`, `E-PYADAPTER-*`, `E-DEV-*`,
`E-ANDROID-*`, `E-PACKAGE-*`). Game-engine-specific codes
(`E-GODOT-*`, `E-BEVY-*`, `E-UNITY-*`, `E-UNREAL-*`, `E-GAME-*`) are in
[docs/game-development/troubleshooting.md](game-development/troubleshooting.md)
instead — don't expect to find them in the general table.

Read the code family, not just the message: `E-ADAPTER-*` codes are
about the generic out-of-process *mechanism* (timeout, malformed
protocol response, toolchain missing); `E-PYADAPTER-*`/equivalent
per-language codes are about the adapter script's own business logic
(a missing input, the script itself exiting non-zero). Seeing the
mechanism-level code when you expected the business-logic one (or vice
versa) is itself a useful clue about where the real problem is.

## 2. Reproduce without a build

```sh
rai check [--target <name>] [--json]
```

validates the project and resolves every target's adapter *without*
writing any output — most configuration and resolution problems show up
here, faster than a full build.

```sh
rai doctor
```

tells you whether the real problem is "my project is misconfigured" or
"a toolchain an adapter needs isn't actually on this machine." It
genuinely invokes each toolchain (trying every known alias, e.g.
`python3`/`python`/`py`) rather than just checking `PATH` existence —
trust its answer over your own assumption about what's installed.

## 3. Use `--json` where it's supported

`rai check --json` and `rai adapter list --json` (and several `rai
game *` subcommands — see [docs/cli-reference.md](cli-reference.md))
produce machine-readable output you can pipe into `jq` or a script, and
it's the same data a CI job would consume. Note `--json` is not
universal yet — `rai build`/`rai doctor` don't have it (a real, tracked
gap, not an oversight — see [docs/roadmap.md](roadmap.md)'s CLI table).

## 4. Inspect the build/test reports on disk

Every `rai build` writes `dist/build-report.json`
(`omniforge.dev/build-report/v1`); every `rai test` writes
`dist/test-report.json` (`omniforge.dev/test-report/v1`). Both are
plain, schema-validated JSON — read them directly when a command's own
terminal output isn't enough detail, especially for `--allow-partial`
builds where one target's real failure reason is otherwise easy to miss
among several targets' summaries.

## 5. Debugging a Rust-side panic or unexpected behavior

```sh
RUST_BACKTRACE=1 cargo run -p omni-cli -- <args>
RUST_BACKTRACE=full cargo run -p omni-cli -- <args>   # for a fuller trace through dependencies
```

Since `omni-cli` exposes a `lib` target (`omni_cli`, see
[ADR 0004](decisions/0004-cli-lib-split.md)), you can also write a tiny
throwaway test or `#[test]` in-place that calls the internal function
directly — this is exactly why the existing adapter test files
(`crates/omni-cli/tests/node_backend_adapter.rs` and siblings) are
white-box rather than only shelling out to the compiled binary.

## 6. Debugging an out-of-process adapter

Out-of-process adapters (`python-backend`, `node-backend`,
`typescript-backend`) speak a versioned JSON protocol over stdin/stdout
— see [docs/adapter-protocol.md](adapter-protocol.md) for the exact
request/response shape. Things that go wrong here and how to tell them
apart:

- **The adapter process itself won't start** → `E-ADAPTER-TOOLCHAIN-MISSING`,
  naming every launcher alias tried. Fix: install/expose the real
  interpreter; confirm with `rai doctor`.
- **It starts but never responds (or takes too long)** →
  `E-ADAPTER-TIMEOUT` after the enforced timeout. The adapter process is
  stuck, not your script's own logic (a slow *script* trips the
  adapter's own inner timeout, e.g. `E-PYADAPTER-EXECUTION-TIMEOUT`,
  first). Check what the interpreter itself is doing — a hanging
  subprocess it spawned, an infinite loop in the adapter's own wrapper
  code, not your component.
- **It responds, but the response isn't valid protocol** →
  `E-ADAPTER-PROTOCOL-MALFORMED`/`E-ADAPTER-PROTOCOL-EMPTY-RESPONSE`.
  This points at a bug in the adapter script itself (commonly: it wrote
  something extra to stdout alongside the one JSON response line — recall
  every adapter's logging must go to stderr only, never stdout). Please
  report this rather than treating it as a project-config problem.
- **Your own component script fails** → a per-adapter business-logic
  code (`E-PYADAPTER-EXECUTION-FAILED` and siblings), whose diagnostic
  includes the script's real captured stderr tail — read that tail
  first, it's usually the actual Python/Node/Go/etc. traceback.

Remember the environment an adapter child process sees is deliberately
minimal (`PATH`, `SystemRoot`, `SystemDrive`, `TEMP`, `TMP`, `HOME`,
`USERPROFILE` only — see `crates/omni-adapter-api/src/process.rs`'s
`controlled_env`) — a script that depends on some other environment
variable from your shell will fail here even though it works when you
run it directly; that's enforced isolation, not a bug to work around by
widening the allowlist casually.

## 7. Debugging a hung or misbehaving `rai dev` process

`rai dev` supervises a long-lived child process for any target whose
adapter declares a `dev` capability (`adapter.yaml`'s `dev` block — see
[docs/adapter-protocol.md](adapter-protocol.md#dev-serve-capability-adapteryamls-optional-dev-block)).
If a dev-served target never becomes ready, or exits early:

- `E-DEVSERVER-SPAWN-FAILED` / `E-DEVSERVER-READY-TIMEOUT` /
  `E-DEVSERVER-EXITED-BEFORE-READY` / `E-DEVSERVER-EXITED-EARLY` /
  `E-DEVSERVER-UNEXPECTED-OUTPUT` all include the process's own stderr
  tail — read that first.
- `E-DEV-PORT-CONFLICT` means two targets are pinned (via `omni.yaml` or
  `--port`) to the *same* explicit port — this is caught before
  anything is spawned, not a race.
- If Ctrl-C doesn't seem to stop a dev-served process cleanly, that's a
  real bug to report, not expected behavior — the shutdown path is a
  graceful signal (`SIGTERM`/`CTRL_BREAK_EVENT`) followed by a bounded
  grace period and then a hard kill; it's covered by
  `crates/omni-cli/tests/dev_lifecycle.rs` against the real compiled
  binary, so a regression here is a genuine finding worth a bug report.

## 8. When none of the above explains it

Check [docs/security-model.md](security-model.md) for what's enforced
by design (no shell invocation, path-traversal/symlink-escape
rejection, a controlled subprocess environment) — a surprising failure
that looks like "OmniForge won't let me do X" is sometimes this working
as intended, not a bug. If it's genuinely unexplained after that, open
an issue per [docs/ISSUE_REPORTING.md](ISSUE_REPORTING.md) with the
exact command, the full diagnostic output, and `rai doctor`'s output.
