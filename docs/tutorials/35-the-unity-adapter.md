# 35. Using the Unity adapter

## Purpose and expected outcome

Understand exactly what `crates/omni-unity-adapter` can detect today,
why every build-affecting operation is Blocked in this project's
reference environment, and what two specific, real steps would unblock
it.

## Prerequisites

- [32. Understanding OmniForge game development architecture](32-game-development-architecture.md)

## Status, stated plainly

**Implemented (detection/module/license-aware only).** This project's
own development machine genuinely has Unity 6000.5.7f1 installed (found
via Unity Hub's real install-directory naming) — but it has never been
activated with a Unity ID license, and the Android Build Support module
is not installed. Every build-affecting operation deliberately never
attempts an unlicensed batchmode build (a real risk of hanging rather
than failing cleanly) — it reports Blocked from real filesystem
evidence instead.

## What the adapter does

- **Detection**: finds the real Unity Hub install-directory naming
  convention and reports the installed editor version.
- **Installed-module inventory**: checks whether the Android Build
  Support module is present for that editor version.
- **License-file detection**: checks for an activated Unity license —
  this machine has none.
- **Every build-affecting operation** (`import_assets`,
  `headless_validate`, `launch_editor`, `export_android`,
  `export_windows`, `run_tests`): reports Blocked with a clear,
  actionable diagnostic rather than attempting an unlicensed batchmode
  build.

## Unblocking it (two real, interactive steps — not automatable)

1. **Activate a license.** Even the free Personal tier needs this
   one-time step; Unity Hub prompts for it the first time you open the
   editor after installing. This is the specific step this project's
   own machine is missing.
2. **Install the Android Build Support module** via Unity Hub's module
   manager for the installed editor version — also missing here.
3. Set `UNITY_EDITOR_PATH` to the real `Unity.exe`/`Unity` binary if
   `rai game doctor` doesn't find it via Unity Hub's default layout.

Neither the license activation nor the module install can be done by
an automated process — they're real account/interactive-UI actions a
human must complete.

## Using it (as far as this environment allows)

```sh
rai game engines     # shows Unity is detected, version 6000.5.7f1, but license/module missing
rai game doctor       # inside a configured Unity game.yaml project: same check, scoped to that project
```

Build/export/test/dev commands against a Unity `game.yaml` project will
report Blocked until both steps above are completed on your machine.

## Common errors

- **Expecting a build despite no activated license** — the adapter
  will never attempt this; it's a deliberate safety choice, not a bug.
- **Confusing "installed" with "usable"** — `rai game engines` reports
  both separately; check which one is actually missing before filing an
  issue.

## Related tutorials

- [32. Understanding OmniForge game development architecture](32-game-development-architecture.md)
- [34. The Bevy adapter](34-the-bevy-adapter.md) — the one engine that needed zero new installs
- [docs/game-development/ENGINE-COMPARISON.md](../game-development/ENGINE-COMPARISON.md) — full general-capability comparison across all four engines
