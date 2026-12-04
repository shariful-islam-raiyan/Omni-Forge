# Game-development roadmap

This is the game-development-specific roadmap. The main project-wide
roadmap is [`docs/roadmap.md`](../roadmap.md) (which includes a
summarized version of this section); this page is the detailed view.

## What's real today

- Game project schema, `GameEngineAdapter` contract, all four engine
  adapters (one fully verified — Bevy; three honestly Blocked for
  stated, specific reasons).
- `rai game init/validate/engines/doctor/dev/build/export/test/info/
  assets/templates` — all real.
- Three shipped starters: `examples/open-world-android` (Godot,
  GTA-inspired, Blocked on install), `examples/bevy-2d-platformer` and
  `examples/bevy-3d-thirdperson` (both Bevy, **genuinely built and
  launched this session**).
- 20 genre guides (`docs/game-types/`) + 20 system guides
  (`docs/game-systems/`) + this master documentation set.

## Immediate next steps (in priority order)

1. **Install Godot** on this (or another) development machine and
   re-run `OMNIFORGE_RUN_GODOT_E2E=1 cargo test -p omni-godot-adapter`
   — this single step unblocks real Android export, APK verification,
   install, and launch for the flagship example, with zero code
   changes needed (the adapter and test are already written).
2. Measure real performance once step 1 produces a real APK — install
   it on one of this machine's existing AVDs, launch it, record real
   FPS/memory numbers, and update
   [`mobile-optimization.md`](mobile-optimization.md) with them.
3. Open `examples/open-world-android/game/project.godot` in a real
   Godot editor at least once — confirm every hand-authored `.gd`/
   `.tscn` file actually parses and behaves as intended; fix whatever
   a real editor finds (there will likely be something; none of this
   content has been run yet).
4. If Unity integration matters to you: log into Unity Hub with a
   Unity ID, activate a license, and install the Android Build
   Support module — then `rai game doctor` should report it ready.

## Medium-term (real systems to build next)

In the order [`docs/game-types/gta-style-open-world.md`](../game-types/gta-style-open-world.md)'s
staged roadmap suggests: combat + wanted system (stage 7), a larger
world (stage 8), interior locations (stage 9), advanced graphics
(stage 10, needs real device profiling first), Android optimization
(stage 11), Android release prep (stage 12). None of these have
started.

Independently of the GTA-style roadmap: audio and animation systems
are currently the most widely-needed gaps (every example in this
ecosystem is silent and non-animated) — building even a minimal
version of each would improve every genre guide's realism at once.

## Longer-term / exploratory

- A real Unreal adapter build/export path, once a licensed
  installation exists somewhere to verify against.
- Bevy Android export (`cargo-apk`/`cargo-ndk` + the NDK) — would make
  Bevy's already-verified build pipeline Android-capable too.
- Multiplayer (see `docs/game-systems/multiplayer-system.md`'s
  roadmap) — the single least-built-out area in this entire ecosystem.
- Wiring `game.yaml`'s `rendering.profile`/`performance_targets` to
  actual runtime/export-time behavior (currently schema-validated,
  not yet enforced — see `docs/game-systems/graphics-and-rendering.md`).

## Status tracking

This file is a summary. The authoritative, continuously-updated,
per-item status matrix is
[`OMNIFORGE_GAME_ECOSYSTEM_STATUS.md`](https://github.com/shariful-islam-raiyan/Omni-Forge/blob/main/OMNIFORGE_GAME_ECOSYSTEM_STATUS.md)
at the repository root — check that first for the current state of
any specific item mentioned here.
