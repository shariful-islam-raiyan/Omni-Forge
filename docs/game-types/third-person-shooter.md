# Third-person shooter

**Engine recommendation**: **Godot** — the third-person camera rig
already built for `examples/open-world-android`
(`SpringArm3D` + drag-look) is the exact camera foundation this genre
needs; see [ADR 0020](../decisions/0020-game-engine-selection.md) for
the full engine comparison.

## What this genre is

Combat with ranged weapons viewed from behind/over-the-shoulder of the
player character — shares its camera with `3d-action-adventure.md` but
is built around gunplay rather than melee.

## Core systems needed

| System | Notes |
|---|---|
| Player controller + camera | **Directly reusable from `examples/open-world-android`** — `player/player.gd`'s `SpringArm3D`/drag-look rig is exactly this genre's camera, no first-person adaptation needed (unlike `fps.md`) |
| Weapon system | Raycast/projectile hit detection, cover mechanics, aim-down-sights camera offset — not implemented |
| Cover system | Often genre-defining (snap-to-cover) — not implemented anywhere here |
| Audio | Gunshots, hit feedback, cover-related ambient cues |
| Animation | Aiming/shooting animation layered over movement — not implemented |

## Assets needed

Character + weapon models/animations, cover-friendly level geometry
(waist-high obstacles, etc.).

## AI

Cover-aware enemy AI is significantly more complex than the open-world
example's simple waypoint NPCs — a real, unimplemented next step; see
`docs/game-systems/npc-ai.md`.

## Mobile considerations

Aim-assist is usually necessary for touch controls in this genre (true
1:1 touch aiming is much harder to play accurately than a controller
or mouse) — a real design decision to make early, not implemented here.

## Performance considerations

Multiple AI combatants with cover-seeking logic plus particle-heavy
weapon VFX are the real cost drivers.

## Testing / Build / Export

Same `rai game *` pipeline.

## What OmniForge supports today / what's missing

Supported: the entire camera/movement foundation, directly reusable
with zero changes. Missing: weapons, cover, combat AI, aim-assist.

## Roadmap

1. Start from `examples/open-world-android`'s player controller
unmodified. 2. Add a raycast weapon + aim-down-sights camera offset.
3. One cover-aware enemy. 4. A combat-focused test arena.

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-tps-game }
engine: { name: godot, version: "4.7" }
game_type: 3d
target_platforms: [android, windows]
main_scene: world/main.tscn
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game build android`.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
