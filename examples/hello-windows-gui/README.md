# hello-windows-gui

Demonstrates a real native Win32 GUI surface using the **same**
`windows-desktop` adapter `examples/hello-windows` uses — no new
adapter, no new crate dependency. The project's own `main.rs.tmpl` is a
complete, unrestricted Rust source file compiled directly by `rustc`;
the adapter never inspects or restricts what Win32 APIs it calls. This
example calls `user32.dll`'s `MessageBoxW` via a raw `extern "system"`
FFI declaration — the same style this project's own
`crates/omni-adapter-api/src/devserver.rs` already uses for
`kernel32.dll`'s `GenerateConsoleCtrlEvent`.

## What this demonstrates

- A real, modal, on-screen Win32 dialog (`MessageBoxW`) — not a console
  window, not a simulation.
- That `windows-desktop`'s template mechanism already supports this
  today: the adapter itself needed zero changes.
- A real, working way to make a blocking GUI call observable by an
  unattended build/test: a background thread uses `FindWindowW` to
  locate the real dialog by its exact title, then sends it a real
  `WM_CLOSE` a few hundred milliseconds after it appears. `rai build
  windows` genuinely runs the compiled `.exe` (bounded by a 10s
  timeout) and captures its stdout — `GUI_SHOWN <title>` is printed
  before the (real, on-screen, momentarily-visible) dialog appears,
  `GUI_DISMISSED` after it closes.

## Required toolchain

A Rust toolchain (`rustc` on `PATH`) — the same hard dependency building
`rai` itself already requires. No additional crate, SDK, or Windows SDK
component beyond what a standard Rust install on Windows already needs
to link against `user32.dll` (a default system library).

Windows only — `user32.dll`/`MessageBoxW` do not exist on Linux/macOS.

## Project structure

```
hello-windows-gui/
├── omni.yaml                                  # windows target, windows-desktop adapter
├── windows/app.yaml                            # this build's title/message
└── lib/components/ui.greeting/
    ├── component.yaml                          # declared inputs: title, message
    └── main.rs.tmpl                            # real Win32 MessageBoxW + auto-dismiss
```

## Build

```sh
cd examples/hello-windows-gui
rai check
rai build windows
```

A real dialog will briefly flash on screen during the build (it auto-
closes itself within ~5 seconds) — this is expected and is the whole
point: a real GUI call genuinely executing, not a console program
pretending to be one.

## Expected output

`dist/windows/output.txt`:

```
GUI_SHOWN hello-windows-gui
GUI_DISMISSED
```

## Known limitations

- **Not an interactive application.** The dialog auto-closes itself on
  a timer so the build stays unattended and verifiable — a real end
  user running the compiled `.exe` directly would see the same
  auto-close behavior, since the dismiss logic is baked into the
  binary, not something `rai build` adds externally. Removing the
  auto-dismiss thread (and the `println!`s, which exist for this
  example's own verification) is enough to make it a genuinely
  interactive, human-dismissed dialog instead — try it.
- **One dialog, not a window with a message loop.** This is a modal
  `MessageBoxW` call, not a full `CreateWindowExW`/`RegisterClassExW`
  application window with its own `WndProc` and message loop. A richer
  GUI surface (persistent windows, controls, custom rendering) is a
  real, substantially larger undertaking than this example attempts —
  not claimed here.
- **Windows only**, same as `windows-desktop` itself.
