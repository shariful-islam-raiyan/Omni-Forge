# Game development in OmniForge: overview

## What this is, and what it is not

OmniForge orchestrates real game engines; **it is not a game engine
itself**. It does not render a frame, step physics, or play audio. What
it does (the same role it already plays for web/backend/Android/
Windows targets): project configuration, validated schemas, real
toolchain discovery, safe subprocess invocation, build orchestration,
diagnostics, and a consistent CLI — now extended to cover Godot (real)
and Unreal Engine (design/detection only in this environment).

**OmniForge is not a replacement for Unreal Engine or Godot**, and
nothing in this repository claims a generated or scaffolded project is
a finished, playable commercial game. `examples/open-world-android` is
explicitly a vertical slice, and its own README states exactly which
parts have been run-verified and which have not.

## The pieces

- **`specs/game-project.schema.json`** (`omniforge.dev/game-project/v1`)
  — a versioned, core-validated manifest (`game.yaml`) describing one
  game project: engine + version, game type, target platforms, main
  scene, assets, world/rendering/input/physics configuration, Android
  packaging metadata, build profiles, performance targets, and a test
  command. See [project-format.md](../project-format.md) for exactly
  how it relates to `omni.yaml` (an additive, optional `game.entry`
  field — not a second, disconnected manifest).
- **`crates/omni-game-api`** — the `GameEngineAdapter` contract every
  engine adapter implements: engine detection, version probing,
  structural project validation, asset import, headless validation,
  editor launch, per-platform export, test execution, and artifact
  inspection. See [engine-adapters.md](engine-adapters.md).
- **`crates/omni-godot-adapter`** — the real Godot adapter: toolchain
  discovery, and real `godot` CLI invocations through the same
  no-shell/controlled-env/timeout subprocess discipline every other
  OmniForge adapter uses.
- **`crates/omni-unreal-adapter`** — real installation/`.uproject`/UAT
  discovery; every build-affecting operation reports BLOCKED rather
  than attempting anything, because Unreal Engine is not installed in
  this development environment. See
  [`docs/decisions/0020-game-engine-selection.md`](../decisions/0020-game-engine-selection.md)
  for the full comparison and why Godot was chosen for the first
  verified vertical slice.
- **`rai game *`** — the CLI surface: `init`, `validate`, `engines`,
  `doctor`, `dev`, `build <platform>`, `export android|windows`, `test`,
  `info`, `assets`, `templates`. Every command performs real work; see
  [`cli-reference.md`](../cli-reference.md#rai-game-initvalidateenginesdoctordevbuildexporttestinfoassetstemplates)
  for the full per-command reference (arguments, prerequisites, exit
  codes, per-engine capability matrix), or
  `crates/omni-cli/src/commands/game.rs` directly for the implementation.
- **`examples/open-world-android`** — the original, GTA-inspired (not
  GTA) vertical slice: a small procedural city district, a third-person
  player, one drivable vehicle, NPCs, one mission, a mobile touch HUD,
  and basic save/load. See its own README for exact implemented-vs-
  verified status.

## Why `rai game *` doesn't go through `rai build <target>`

Every existing adapter (`web-static`, `android-gradle`,
`windows-desktop`, the backend adapters) ultimately compiles or renders
one of OmniForge's own *components* (`component.yaml` + a template or
source file OmniForge itself resolves). A real Godot or Unreal project
is not decomposed into OmniForge components at all — it is a whole,
engine-owned project tree the engine understands end to end. Routing it
through `omni-core`'s component resolver (which expects at least a
notion of a "root component" per target) would mean inventing a fake
component just to satisfy a model that doesn't fit, which is exactly
the kind of dishonest architectural fit this project avoids elsewhere.
`rai game *` commands therefore call a `GameEngineAdapter` directly,
driven by `omni.yaml`'s new, additive, optional `game.entry` field —
see `crates/omni-game-api`'s own module documentation for the full
reasoning, and [engine-adapters.md](engine-adapters.md) for the
contract itself.

## Status, honestly

| Capability | Status |
|---|---|
| Game project schema + core validation | Implemented, verified |
| `GameEngineAdapter` contract | Implemented, verified (unit-tested) |
| Godot adapter: detection, structural validation, artifact inspection | Implemented, verified (Godot absent → correctly reports missing, never fakes success) |
| Godot adapter: real engine invocation (import/headless-validate/export) | Implemented, **verification BLOCKED** — Godot is not installed on this development machine |
| Unreal adapter: installation/`.uproject`/UAT discovery | Implemented, verified |
| Unreal adapter: any build-affecting operation | **BLOCKED** — no Unreal installation in this environment |
| `rai game *` CLI | Implemented, verified end to end (against the real example, with the real toolchain-missing failure path) |
| `examples/open-world-android` gameplay (player/vehicle/NPCs/mission/HUD/save) | Implemented, **run-verification BLOCKED** (never opened in a real Godot editor in this session) |
| Android export (real APK) | **Not attempted** in this session |
| Performance measurement on real hardware | **Not attempted** — no build exists yet to measure |

See `OMNIFORGE_GAME_DEVELOPMENT_REPORT.md` at the repository root for
the full, dated breakdown with commit hashes.
