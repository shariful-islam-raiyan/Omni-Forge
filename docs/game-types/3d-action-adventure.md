# 3D action-adventure

**Engine recommendation**: **Godot** for an indie-scoped original
game (real adapter exists here); **Unreal** if the project's ambitions
genuinely need Nanite/Lumen-grade visuals and a real installation
becomes available (design-only adapter today — see
[ADR 0020](../decisions/0020-game-engine-selection.md)).

## What this genre is

Exploration + combat + light puzzle-solving in a 3D world, smaller in
scope than a full open-world game (`open-world.md`) but sharing most of
the same core systems — a third-person controller, combat, and an
explorable (if not city-scale) environment.

## Core systems needed

| System | Notes |
|---|---|
| Player controller | Same `CharacterBody3D`/`SpringArm3D` pattern as `examples/open-world-android/game/player/player.gd` |
| Combat | Melee/ranged hit detection, health — see `docs/game-systems/combat-system.md` (design-level, not implemented) |
| Camera | Third-person, often with combat-lock-on behavior — not implemented |
| Physics | Standard 3D collision; combat needs hitbox/hurtbox shapes beyond movement collision |
| Interaction | `Area3D`-based interact checks — the same pattern already used for vehicle entry in `player.gd` generalizes directly to item pickups/NPC talk |
| Audio | Combat SFX, ambient, music stingers |
| Animation | A real combat animation state machine (attack/hit/dodge) — not implemented |

## Assets needed

Character + enemy models/animations, environment art, weapon/prop
models, VFX (hit sparks, etc.) — none exist in this repository.

## AI

Enemy combat AI (aggro ranges, attack patterns) — see
`docs/game-systems/npc-ai.md`; not implemented.

## Networking

Usually single-player; skip unless building co-op.

## Save/load

Same JSON pattern as `examples/open-world-android`.

## Mobile considerations

Combat input (attack/dodge buttons) on top of movement/camera touch
controls — `examples/open-world-android/game/ui/mobile_hud.gd`'s
Interact/Jump button pattern extends directly to Attack/Dodge buttons.

## Performance considerations

Combat VFX (particles) and multiple animated enemies on screen are the
real cost drivers; budget mobile performance testing around combat
scenes specifically, not just exploration.

## Testing / Build / Export

Same `rai game *` pipeline.

## What OmniForge supports today / what's missing

Supported: the movement/camera/interaction foundation (shared code
with the open-world example). Missing: everything combat-specific —
health, hit detection, enemy AI, combat animation.

## Roadmap

1. Reuse the open-world player controller as a base. 2. Health +
hit-detection (`Area3D` hitboxes). 3. One enemy type with basic attack
AI. 4. Combat animation state machine. 5. A small explorable area with
one real objective.

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-action-adventure }
engine: { name: godot, version: "4.7" }
game_type: 3d
target_platforms: [android, windows]
main_scene: world/main.tscn
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game build android`.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
