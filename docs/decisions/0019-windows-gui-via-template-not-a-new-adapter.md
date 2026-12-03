# ADR 0019: A real Win32 GUI surface, via the existing `windows-desktop` template — no new adapter

## Status
Accepted.

## Context
ADR 0016 scoped `windows-desktop` to console-only output explicitly
because "a blocking GUI call can't be exercised by an automated test" —
a real, honest limitation at the time, not an architectural ceiling. The
project's own roadmap has since carried "a real GUI desktop target" as a
distinct, unimplemented item. Before building a second adapter (or
adding GUI-specific branching to the existing one), this investigated
whether `windows-desktop`'s *existing* mechanism already permits a real
GUI surface without any code change at all.

It does. `windows-desktop`'s template (`rust_template.rs`) is a plain
`{{field}}`-substitution renderer with no awareness of what the
surrounding Rust code does — the template a project author supplies
*is* the entire `main.rs`, compiled directly by `rustc`. Nothing in the
adapter inspects, restricts, or special-cases which Win32 APIs that
source calls. This was proven directly: a template calling
`user32.dll`'s `MessageBoxW` via a raw `extern "system"` FFI block
(the same style `crates/omni-adapter-api/src/devserver.rs` already uses
for `kernel32.dll`'s `GenerateConsoleCtrlEvent` — `#[link(name = "...")]`
on an `extern "system"` block, no new crate dependency) compiled and ran
through the unmodified adapter on the first try.

The real obstacle ADR 0016 identified — "a blocking GUI call can't be
exercised by an automated test" — turned out to be solvable without
weakening the test, not a reason to avoid GUI entirely: the *same*
template can include a background thread that uses `FindWindowW` to
locate the real, on-screen dialog by its exact title and send it a real
`WM_CLOSE` a few hundred milliseconds after it appears. This makes the
whole round trip — dialog genuinely renders, then genuinely closes
itself — observable by `rai build windows`'s existing bounded run
timeout (10s) and by a real, deterministic, non-flaky automated test,
without faking, skipping, or mocking the GUI call itself.

## Decision
No new adapter, no new target name, no change to `windows-desktop`
itself. `examples/hello-windows-gui` demonstrates the capability as a
*template*, proving:

1. The existing adapter already supports this — zero lines of adapter
   code changed.
2. A real, on-screen, modal Win32 dialog (`MessageBoxW`) genuinely
   appears and genuinely closes, verified by a real integration test
   (`crates/omni-windows-adapter/tests/compile.rs::
   a_real_win32_gui_dialog_compiles_runs_and_auto_dismisses_cleanly`)
   that asserts on real captured stdout (`GUI_SHOWN`/`GUI_DISMISSED`),
   run five times in direct succession during this work with zero
   flakes.
3. `windows-desktop`'s own default example (`examples/hello-windows`)
   stays exactly as it was — console-only, unmodified. The mission's own
   instruction to "keep the existing console executable target
   separate" and "do not label a console executable as a GUI
   application" is satisfied structurally: the console example and the
   GUI example are two different project directories using the same
   adapter with two different templates, never conflated.

## Consequences
- **What this proves**: a real Win32 GUI API call, genuinely compiled
  and genuinely executed, with automated, repeatable verification.
- **What this does not claim**: this is one modal dialog
  (`MessageBoxW`), not a persistent application window with its own
  `WndProc`/message loop (`CreateWindowExW`/`RegisterClassExW`). A
  richer GUI surface (custom-rendered windows, controls, user
  interaction beyond dismissing one dialog) is a substantially larger
  undertaking, genuinely not attempted here, and remains open —
  see `docs/roadmap.md`.
- **The auto-dismiss mechanism is example/test infrastructure, not an
  adapter feature.** A real end user's own template without the
  dismiss-thread would show a genuinely interactive, human-dismissed
  dialog — the auto-dismiss exists only so *this project's own*
  example/test can verify the behavior unattended. Nothing in the
  adapter enforces, requires, or even knows about it.
- Linux/macOS desktop targets remain unimplemented (ADR 0016's original
  scope statement, unchanged) — `user32.dll` has no equivalent there,
  and this ADR does not change that.
