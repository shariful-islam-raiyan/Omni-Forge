# Strategy

**Engine recommendation**: **Godot** for a 2D/isometric strategy game
(mature UI/tilemap tooling); **Bevy** is a genuinely strong fit too —
its ECS architecture maps naturally onto "hundreds of units with simple
per-unit state," and it's the one engine already proven buildable in
this ecosystem (`examples/bevy-2d-platformer`).

## What this genre is

Turn-based or real-time management of multiple units/resources from a
top-down or isometric view — the core engineering challenge is usually
UI (selection, orders, resource panels) and unit-count scalability, not
movement physics.

## Core systems needed

| System | Notes |
|---|---|
| Camera | Top-down/isometric pan+zoom, not a character-follow camera — a different pattern from every other genre in this library |
| Unit selection + orders | Click/drag-select, right-click-move-style input — not implemented anywhere here |
| Pathfinding | Real grid/navmesh pathfinding for potentially many units at once — Godot's `NavigationServer2D`/`3D`, or a custom grid solver in Bevy (ECS fits "many entities, simple per-entity logic" well) |
| Resource/economy UI | Often the majority of actual UI work in this genre |
| AI (if single-player) | Opponent strategy logic — a real, separate problem from unit pathfinding |
| Fog of war (if applicable) | Visibility/reveal system |

## Assets needed

Unit/building sprites or low-poly models, terrain tiles, UI panel
skins.

## Networking

Real-time strategy multiplayer needs deterministic simulation or
rollback — one of the hardest networking problems in game development;
see `docs/game-systems/multiplayer-system.md`. Turn-based strategy
networking is much simpler (just send the completed turn).

## Mobile considerations

Pan/zoom/select gestures replace the joystick-based controls every
other genre here uses — a genuinely different mobile input problem,
not yet solved anywhere in this repository.

## Performance considerations

Unit count is the real scaling axis — an ECS architecture (Bevy) has a
real, structural advantage here over per-node scripting (Godot) once
unit counts get large, though Godot is entirely capable at moderate
scale.

## Testing / Build / Export

Same `rai game *` pipeline, for either engine.

## What OmniForge supports today / what's missing

Supported: the generic pipeline for both Godot and Bevy. Missing:
every strategy-specific system — no selection/pathfinding/fog-of-war
exists in this repository for either engine.

## Roadmap

1. Top-down camera + pan/zoom input. 2. Click-to-select + move-order
input. 3. Grid pathfinding for a handful of units. 4. A minimal
resource/economy UI. 5. Scale-test unit count before adding AI.

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-strategy-game }
engine: { name: bevy, version: "0.14" }
game_type: 2d
target_platforms: [windows]
main_scene: src/main.rs
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game build windows`.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
