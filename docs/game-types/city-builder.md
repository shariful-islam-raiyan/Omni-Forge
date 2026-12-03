# City builder

**Engine recommendation**: **Bevy** — city builders are fundamentally
"thousands of simple entities with per-entity state" (buildings,
citizens, resource flows), which is exactly what an ECS architecture
is built for. Godot is also capable (and has better out-of-the-box
tilemap/UI tooling) but the simulation-scale argument favors Bevy here
more than in most other genres.

## What this genre is

Grid- or free-placement building, resource/economy simulation,
(sometimes) citizen/traffic simulation, viewed from a top-down or
isometric camera — closely related to `strategy.md` and `simulation.md`
but centered on construction and growth rather than combat/competition.

## Core systems needed

| System | Notes |
|---|---|
| Camera | Top-down/isometric pan+zoom, same as `strategy.md` |
| Grid placement | Snap-to-grid building placement with validity checking (overlap, terrain) — not implemented anywhere here |
| Resource/economy simulation | Production/consumption chains — the genre's core system, not implemented |
| Citizen/traffic simulation (if applicable) | Can reuse a waypoint-following pattern like `examples/open-world-android/game/npc/npc.gd` at much larger scale — Bevy's ECS is the real advantage once citizen counts grow large |
| UI | Build menus, resource panels — significant UI surface, same concern as `strategy.md` |

## Assets needed

Building models/sprites per type, terrain tiles, UI icons.

## AI

Citizen "AI" is usually simple need-based behavior (go to work, go
home) rather than combat AI — a real, different design problem from
every combat-focused genre in this library.

## Mobile considerations

Pan/zoom/placement gestures, same concern as `strategy.md`.

## Performance considerations

**This is the genre most likely to need real entity-count scale
testing** — hundreds or thousands of citizens/buildings is a realistic
target, which is exactly the scenario an ECS (Bevy) is designed to
handle efficiently; this is worth deciding before writing the
simulation, not after it's already slow.

## Testing / Build / Export

Same `rai game *` pipeline.

## What OmniForge supports today / what's missing

Supported: the generic pipeline, the real Bevy adapter/build path
(verified working). Missing: every city-builder-specific system.

## Roadmap

1. Grid placement + validity checking. 2. One resource production
chain (e.g. "houses consume food, farms produce food"). 3. A handful
of citizens with simple need-based movement. 4. Scale-test citizen
count. 5. Build-menu UI.

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-city-builder }
engine: { name: bevy, version: "0.14" }
game_type: 2d
target_platforms: [windows]
main_scene: src/main.rs
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game build windows`.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
