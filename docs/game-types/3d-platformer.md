# 3D platformer

**Engine recommendation**: **Godot** — `CharacterBody3D` plus
`SpringArm3D` for a third-person camera is exactly the combination
`examples/open-world-android/game/player/player.gd` already uses for
its own character controller. Blocked on this machine (not installed),
but the real reference code already exists.

## What this genre is

3D movement-and-jumping with precise platforming (precision jumps,
wall-jumps, double-jumps, moving platforms), as opposed to the more
exploration/combat-focused `3d-action-adventure.md`.

## Core systems needed

| System | Notes |
|---|---|
| Player controller | `CharacterBody3D` + `move_and_slide()` — see `player/player.gd` for a real, run-verification-pending reference (walk/run/jump already implemented there) |
| Camera | Third-person `SpringArm3D` boom, already implemented the same way in `player.gd` |
| Physics | Precise collision shapes matter more here than in action games — `CapsuleShape3D` is standard but platforming often needs tighter tuning than an open-world character |
| Input | Jump timing/buffering matters a lot for "feel" — not yet tuned in the reference code (it's a straightforward ground-check jump) |
| Audio | Jump/land/collect SFX |
| Animation | A real animation state machine (idle/run/jump/fall) — not implemented; the reference capsule has no skeletal mesh |

## Assets needed

A rigged character model + animations, platform/level geometry,
collectible models. `examples/open-world-android` deliberately uses
zero external assets (primitive meshes only) — a real 3D platformer
needs actual character art sooner than an open-world game does, since
movement feel and animation are the genre's core.

## AI

Usually minimal (simple patrol enemies at most); not the genre's focus.

## Networking

Rare; skip unless building co-op platforming.

## Save/load

Level/checkpoint progress — same JSON pattern as elsewhere.

## Mobile considerations

Precise jump timing is hard with touch controls — budget real design
time for touch-jump responsiveness, not just a working button.

## Performance considerations

Tight camera/collision tuning matters more than raw rendering cost for
this genre; most 3D platformers are not graphically demanding.

## Testing / Build / Export

Same `rai game *` pipeline.

## What OmniForge supports today / what's missing

Supported: the player controller's real movement/jump/camera code
already exists (shared with the open-world example). Missing:
animation, moving platforms, a real level made of platforming
geometry (today's "level" is a flat city grid, not platforming terrain).

## Roadmap

1. Reuse `player.gd`'s movement as a base. 2. Build real platforming
geometry (gaps, moving platforms). 3. Animation state machine.
4. Jump buffering/coyote time tuning. 5. Collectibles + checkpoints.

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-3d-platformer }
engine: { name: godot, version: "4.7" }
game_type: 3d
target_platforms: [android, windows]
main_scene: world/main.tscn
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game build android`.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
