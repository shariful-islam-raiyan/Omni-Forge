# 36. Using the Unreal adapter

## Purpose and expected outcome

Understand exactly what `crates/omni-unreal-adapter` can do without a
real Unreal Engine installation, and what a real installation requires
if you want to go further.

## Prerequisites

- [32. Understanding OmniForge game development architecture](32-game-development-architecture.md)

## Status, stated plainly

**Implemented (detection/`.uproject` validation only).** No Unreal
Engine installation exists in this project's reference environment —
installing one was explicitly declined when asked directly (it requires
an Epic Games account and a 30–100GB download; see
[ADR 0020](../decisions/0020-game-engine-selection.md)). Every
build-affecting operation returns a clearly-coded Blocked result
(`E-UNREAL-ENGINE-NOT-INSTALLED`) with an actionable suggestion — never
an attempt, never a faked success.

## What the adapter does, without the engine installed

- **Installation discovery** (`find_engine_root`): checks the
  `UNREAL_ENGINE_ROOT` environment variable, then common Epic Games
  Launcher Windows install paths for recent versions (5.5–5.8).
- **`.uproject` validation** (`validate_uproject`): real structural JSON
  checks (`FileVersion`, `EngineAssociation` present) — no engine
  binary needed.
- **UAT discovery** (`find_uat`): looks for
  `Engine/Build/BatchFiles/RunUAT.bat`/`.sh` relative to a discovered
  engine root.

## What's Blocked, and why

`import_assets`, `headless_validate`, `launch_editor`, `export_android`,
`export_windows`, and `run_tests` all return Blocked. Real prerequisites
for Android packaging with Unreal specifically (documented, not
assumed): a real Unreal Engine installation via the Epic Games
Launcher, its Android platform support component, and the engine's own
Turnkey-managed Android SDK/NDK/JDK (NDK r27c for the current 5.7/5.8
line).

## Installing Unreal (to move from Blocked to real)

1. Create a free Epic Games account.
2. Install the Epic Games Launcher.
3. Install Unreal Engine through it (30–100GB depending on selected
   components) — budget real time and disk space.
4. For Android: inside the editor, Platforms → SDK Management →
   Android → Install SDK — Unreal's own Turnkey tool installs the
   exact matching SDK/NDK/JDK for your engine version automatically.
5. Set `UNREAL_ENGINE_ROOT` to the installed engine's root directory
   (the one containing `Engine/`) if `rai game doctor` doesn't find it
   automatically.

None of this has been done on this project's own development machine.
The adapter's detection/`.uproject`-validation code is real and will
work the moment a real installation exists — it has simply never been
exercised against one.

## Using it (as far as this environment allows)

```sh
rai game engines     # shows Unreal is not installed here
```

## Common errors

- **`E-UNREAL-ENGINE-NOT-INSTALLED`** — expected until a real Unreal
  installation exists on your machine; follow "Installing Unreal"
  above.
- **Expecting World Partition / Nanite / Lumen support from OmniForge
  itself** — these are real Unreal engine features; OmniForge only
  orchestrates the engine's own CLI, it doesn't add or replace any
  rendering/streaming system.

## Related tutorials

- [32. Understanding OmniForge game development architecture](32-game-development-architecture.md)
- [docs/game-development/ENGINE-COMPARISON.md](../game-development/ENGINE-COMPARISON.md) — Unreal's real engine capabilities (World Partition, Nanite, Lumen) compared honestly against the other three
- [ADR 0020](../decisions/0020-game-engine-selection.md) — the sourced evidence behind why Godot, not Unreal, got the first verified vertical slice
