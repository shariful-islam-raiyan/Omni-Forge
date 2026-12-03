# Survival

**Engine recommendation**: **Godot**, same base as every other 3D
genre here. Survival games are defined by systems (hunger, crafting,
building), not by anything engine-specific.

## What this genre is

Resource gathering, crafting, hunger/health management, usually in an
open or semi-open world, often with building/base construction.

## Core systems needed

| System | Notes |
|---|---|
| Player controller | Shared with `open-world.md`/`gta-style-open-world.md` |
| Inventory + crafting | A data-driven item/recipe system — see `docs/game-systems/inventory-system.md` (design-level, not implemented) |
| Hunger/health/needs | Timed stat decay — not implemented anywhere here |
| Building/construction | Grid or free-placement building — not implemented |
| World resources | Harvestable nodes (trees, rocks) that respawn or deplete — not implemented |
| Save/load | Survival games need to persist a *lot* of world state (built structures, resource-node states) — more demanding than the open-world example's single-mission save |

## Assets needed

Resource/harvestable models, crafting-item icons, building-piece
models, a crafting-UI skin.

## AI

Hostile wildlife/enemy AI with aggro — see `docs/game-systems/npc-ai.md`.

## Mobile considerations

Crafting/building UI is menu-heavy — the same touch-target-sizing
concern as `2d-rpg.md`'s UI, at 3D-game complexity.

## Performance considerations

Persistent world state (every built structure, every depleted
resource node) grows over a playthrough — plan for this explicitly
rather than assuming save-file size stays small.

## Testing / Build / Export

Same `rai game *` pipeline.

## What OmniForge supports today / what's missing

Supported: the open-world movement/streaming foundation. Missing:
every survival-specific system — crafting, needs, building, resource
nodes, and the larger save-data model they all require.

## Roadmap

1. Start from the open-world player/world foundation. 2. Hunger/health
decay over time. 3. Harvestable resource nodes. 4. A minimal crafting
UI + recipe data. 5. Basic building placement. 6. A save system that
actually persists all of the above.

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-survival-game }
engine: { name: godot, version: "4.7" }
game_type: open-world-3d
target_platforms: [android]
main_scene: world/main.tscn
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game build android`.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
