# 30. Understanding desktop targets and their current support

## Purpose and expected outcome

Understand exactly what OmniForge's desktop story covers today — one
real adapter, one platform, two example shapes — and exactly what it
does not, so you don't plan work around desktop capability that doesn't
exist yet.

## Prerequisites

- [12. Language and platform adapters](12-language-and-platform-adapters.md)
- A Windows machine with a Rust toolchain, if you want to build the
  examples yourself (`rustc` is the same hard dependency building `rai`
  itself already requires — no new install).

## The honest summary, first

| Target | Status |
|---|---|
| `windows` | **Implemented, Verified** — a real `windows-desktop` adapter compiles and runs a genuine native Windows executable. |
| `linux` | **Not implemented.** No adapter exists. This project's own development machine cannot build or verify Linux output at all — not a missing-toolchain gap, a different-OS gap. |
| `macos` | **Not implemented.** Same reason as Linux. |

`linux` and `macos` are valid target *names* in `omni.yaml` (the schema
has always accepted them), so a project naming them doesn't fail
*schema* validation — but enabling either with no adapter correctly
fails the build with `E-BUILD-ADAPTER-UNAVAILABLE` rather than
pretending to succeed. There is no partial Linux/macOS support to
"unlock" — it is simply not built yet.

## What `windows-desktop` actually is

Architecturally, it's the same style as `android-gradle` (see
[28. Understanding the Android development workflow](28-the-android-development-workflow.md)):
in-process Rust that safely shells out to a real external tool — here,
`rustc` itself, via the same `omni_adapter_api::process::run_tool`
primitive Gradle invocations use (no shell, controlled environment,
enforced timeout). It renders a root `ui` component's template through
the same fixed `{{field}}`-substitution discipline every other
template-based adapter uses (`rust_template.rs`, a direct sibling of the
Android adapter's `kotlin.rs` — same algorithm, escaping a Rust string
literal instead of a Kotlin one) into a single real `.rs` file, compiles
it with a real `rustc`, and — critically — actually **executes** the
compiled binary, keeping its captured stdout as a real artifact
(`output.txt`), rather than just checking that a file exists. See
[ADR 0016](../decisions/0016-windows-desktop-adapter.md).

## Example 1: console output (`examples/hello-windows`)

```yaml
# omni.yaml (excerpt)
targets:
  windows:
    enabled: true
    adapter: windows-desktop
    entry: windows/app.yaml
```

```sh
cd examples/hello-windows
rai check
rai build windows
```

This produces a real, compiled, genuinely-executed native Windows
executable (a real PE32+ binary) under `dist/windows/`, console output
only — no window, no GUI.

## Example 2: a real Win32 dialog (`examples/hello-windows-gui`)

The *same* adapter, zero code changes, but a different template — one
that calls `user32.dll`'s `MessageBoxW` via a raw `extern "system"` FFI
block. See [ADR 0019](../decisions/0019-windows-gui-via-template-not-a-new-adapter.md)
for the full story of why this needed no new adapter at all: the
template a project author supplies *is* the entire `main.rs`, and
nothing in the adapter inspects or restricts which Win32 APIs it calls.

```sh
cd examples/hello-windows-gui
rai check
rai build windows
```

A real dialog briefly flashes on screen during the build — it
auto-dismisses itself within a few seconds via a background thread that
sends the real window a `WM_CLOSE`, purely so this example's own
automated test can verify the round trip unattended. This is example/
test infrastructure, not an adapter feature: your own template without
that dismiss-thread would show a genuinely interactive, human-dismissed
dialog.

**What this does not claim**: this is one modal dialog, not a
persistent application window with its own message loop
(`CreateWindowExW`/`RegisterClassExW`). A richer GUI surface (custom
windows, controls, real user interaction) is a substantially larger,
genuinely unattempted undertaking.

## Common errors

- **A compile error in your template isn't caught by `rai check`** — it
  should be: `windows-desktop`'s `validate()` runs a real
  `rustc --emit=metadata` type-check before ever claiming success. If
  you see a build fail at `rai build windows` with an error `rai check`
  didn't catch, that's a real regression worth reporting (see
  [39. Debugging, troubleshooting, and CI workflows](39-debugging-troubleshooting-and-ci.md)).
- **Trying this on Linux/macOS** — there is no adapter; don't expect
  `windows-desktop` or any desktop adapter to work there.

## Related tutorials

- [28. Understanding the Android development workflow](28-the-android-development-workflow.md) — the sibling adapter style.
- [31. Platform-specific project configuration](31-platform-specific-project-configuration.md)
- [docs/EXAMPLES.md](../EXAMPLES.md) — catalog entries for both Windows examples.
