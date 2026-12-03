# 2D platformer

**Engine recommendation**: **Bevy** — the only engine in this ecosystem
with a real, verified, buildable starter today
(`examples/bevy-2d-platformer`, built and launched this session — see
its README). Godot is also an excellent, more mature 2D engine (richer
tilemap/animation editor tooling) but is currently Blocked on this
development machine (not installed). Use Godot if you want the editor
tooling and are willing to install it; use Bevy if you want to start
building *right now* with zero new installs.

## What this genre is

Side-scrolling or single-screen 2D movement: running, jumping,
climbing, often with precise collision and "feel"-tuned physics
(variable jump height, coyote time, wall-jumps). Low asset/compute
cost relative to 3D — a strong first genre to prototype in.

## Core systems needed

| System | Notes |
|---|---|
| Player controller | Horizontal movement + gravity + jump; `examples/bevy-2d-platformer/game/src/main.rs` is a real, minimal reference (walk, jump, ground clamp) |
| Camera | Typically a simple 2D follow-camera (not yet implemented in the Bevy starter — a real next step) |
| Physics | 2D rigid-body/kinematic collision — Bevy via `bevy_rapier2d`/`avian2d` (community crates, not yet added), Godot via its built-in `CharacterBody2D` |
| Input | Keyboard/gamepad for desktop; touch buttons for mobile (see `docs/game-systems/mobile-controls.md`) |
| Audio | Jump/land/collect SFX — not implemented in the starter |
| Animation | Sprite-sheet/skeletal 2D animation — not implemented in the starter (one solid-color rectangle today) |

## Assets needed

Sprite sheets, tilesets, parallax backgrounds, SFX/music. The shipped
starter uses **zero external assets** (a flat-colored rectangle,
`Color::srgb`) — see `docs/game-development/assets.md` for why that's a
deliberate choice, not a limitation of the genre.

## AI / networking

Not typically required for a single-player platformer; see
`docs/game-systems/npc-ai.md` if enemies are added.

## Save/load

Checkpoint/level-progress saving — Bevy has no built-in save system
(see `docs/game-systems/save-load.md`'s Bevy section); Godot's
`FileAccess` + JSON pattern (used by `examples/open-world-android`) is
directly reusable for 2D.

## Mobile considerations

Touch-friendly controls (large jump button, a movement joystick or
left/right buttons) — not yet built for this genre's starter; reuse the
pattern in `examples/open-world-android/game/ui/mobile_hud.gd` (Godot)
or build Bevy UI buttons (not yet done).

## Performance considerations

2D platformers are cheap by nature; the real cost driver is usually
sprite-sheet memory and draw-call count on mobile, not physics/AI.

## Testing

`rai game validate` (structural) and `rai game test` (runs
`cargo test` for Bevy by default, or a configured `test.command`) both
work today for this genre the same as any other.

## Build/export

`rai game build windows` is **real and verified** for a Bevy 2D
project (see `examples/bevy-2d-platformer`). Android export for Bevy
needs `cargo-apk`/the NDK (not installed this session — Blocked).
Godot export for a 2D project uses the exact same `rai game build
android` path as the 3D open-world example, since Godot's export
pipeline doesn't distinguish 2D from 3D at that level.

## What OmniForge supports today / what's missing

Supported: project schema, validation, CLI, a real buildable Bevy 2D
starter. Missing: a 2D-specific reusable module (camera follow,
tilemap collision helpers, sprite animation) — none exist yet for
either engine; the current starter is intentionally minimal.

## Roadmap

1. Camera follow + screen bounds. 2. Sprite animation (walk/jump/idle).
3. A real level made of platforms (not just one ground line).
4. Collectibles + a simple score/save system. 5. Mobile touch controls.
6. Android export once Bevy's NDK path or Godot's install exists.

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-platformer }
engine: { name: bevy, version: "0.14" }
game_type: 2d
target_platforms: [windows]
main_scene: src/main.rs
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game doctor`, `rai game
build windows`, `rai game test`.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md)
and, for Bevy specifically, `E-BEVY-*` codes documented in
`crates/omni-bevy-adapter`.
