# 33. Using the Godot adapter

## Purpose and expected outcome

Understand exactly what `crates/omni-godot-adapter` can do today, what
it needs installed to move from Blocked to real, and how to work with
it as far as this project's own development machine allows.

## Prerequisites

- [32. Understanding OmniForge game development architecture](32-game-development-architecture.md)
- To go past structural validation: a real Godot editor executable. See
  "Installing Godot" below.

## Status, stated plainly

**Implemented; engine-invocation Verification Blocked.** Everything
that doesn't require the real Godot binary — detection logic, structural
project validation, artifact inspection against hand-crafted files — is
implemented and unit-tested. Everything that *does* require the real
binary (asset import, headless validation, Android/Windows export) is
implemented as real `run_tool` invocations of documented Godot CLI
flags, but has not been exercised end to end on this project's own
development machine, because Godot is not installed there (declined
when asked directly — see
[ADR 0020](../decisions/0020-game-engine-selection.md)). It is implemented
code, not a stub — but "implemented" is not the same claim as
"verified," and this tutorial does not conflate the two.

## What the adapter does

- **Detection** (`GODOT_BIN` env var, then `godot4`/`godot` on `PATH`,
  then a short list of common per-OS install directories) — a
  best-effort search, since Godot ships as a single portable executable
  with no fixed install location.
- **Version probing**: `godot --version`.
- **Structural validation** (no engine binary needed): confirms
  `project.godot` and the declared main scene exist, that the right
  platform config blocks and `export_presets.cfg` are present when
  needed.
- **Engine-backed operations**: real `godot --headless --path <dir>
  --import`, `--quit` (headless validate), and
  `--export-debug`/`--export-release "<preset>" <output>` (Android/
  Windows export) — using Godot's own default preset names (`"Android"`,
  `"Windows Desktop"`), pinned literals, not independently configurable.
- **Editor launch** (`rai game dev`): spawns `godot --editor --path
  <dir>` as a real, detached process.

## Installing Godot (to move from Blocked to real)

1. Download the editor from <https://godotengine.org/download> — no
   installer, a single portable executable.
2. Put it on `PATH`, or set the `GODOT_BIN` environment variable to its
   full path.
3. For Android export specifically: download the matching version's
   export templates from inside the editor (Editor → Manage Export
   Templates).
4. Run `rai game doctor` to confirm detection.

A **default** (non-custom) Android export needs only OpenJDK 17 +
Android SDK Build-Tools/Platform beyond the engine itself — no NDK. A
**custom**/Gradle build (needed for native plugins) additionally needs
Android NDK r28b.

## Using it

```sh
rai game init                # scaffolds a minimal real Godot project under game/
rai game validate             # structural validation — no engine binary needed
rai game engines              # shows whether Godot is detected on this machine
rai game doctor                # if a game project is configured, checks THAT engine specifically
rai game build windows         # real: godot --headless --export-debug "Windows Desktop" ...
rai game build android         # real: godot --headless --export-debug "Android" ...
rai game dev                    # launches the real editor, if installed
```

`rai game init` scaffolds a minimal, real Godot project
(`game.yaml`, `project.godot`, one empty 3D scene, placeholder export
presets) and prints the `game: { entry: game/game.yaml }` block to add
to `omni.yaml` by hand.

## Common errors

- **`E-GODOT-TOOLCHAIN-MISSING`** — Godot wasn't found. Follow
  "Installing Godot" above, or set `GODOT_BIN` directly.
- **Expecting a built artifact without installing Godot first** — every
  build-affecting operation correctly reports Blocked rather than
  faking success; there is no way around actually installing the
  engine.

## Related tutorials

- [32. Understanding OmniForge game development architecture](32-game-development-architecture.md)
- [34. The Bevy adapter](34-the-bevy-adapter.md) — the one engine that's verified end to end
- [docs/game-development/open-world-architecture.md](../game-development/open-world-architecture.md) — the sector-based pattern `examples/open-world-android` builds on Godot's real primitives
