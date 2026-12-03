# 2D RPG

**Engine recommendation**: **Godot** — its `TileMapLayer`, `Control`-
based UI system (dialogue boxes, inventory grids, stat screens), and
`Resource`-based save-data patterns fit turn-based/dialogue-heavy RPGs
well. (Blocked on this machine — not installed.)

## What this genre is

Top-down or side-view games built around stats, dialogue, inventory,
and (often) turn-based or menu-driven combat rather than real-time
action — the genre lives or dies on its UI and data systems, not its
movement physics.

## Core systems needed

| System | Notes |
|---|---|
| Player controller | Usually simple 4/8-directional top-down movement (see `2d-top-down.md`) |
| Dialogue | A real dialogue-tree system — not implemented anywhere in this repository yet; Godot's `Resource` scripts are a natural fit for authoring branching dialogue as data |
| Inventory | Item data + a UI grid — see `docs/game-systems/inventory-system.md` (design-level, not yet implemented) |
| Combat | Turn-based (menu-driven, no physics) or light real-time — neither implemented yet |
| UI | The majority of an RPG's actual engineering effort; Godot's `Control` node tree is the real tool |
| Audio | Ambient/battle music, UI SFX |
| Animation | Sprite-based, often simpler than action games (fewer states) |

## Assets needed

Character/enemy sprites, tilesets, portrait art, UI skin assets, item
icons. None exist in this repository yet.

## AI

Enemy behavior in turn-based combat is usually simple decision logic
(not pathfinding) — a real, much smaller problem than real-time-action
NPC AI.

## Networking

Rare for single-player RPGs; skip unless building co-op.

## Save/load

The genre's most important system after dialogue — players expect to
save mid-game, often with multiple slots. The JSON-via-`FileAccess`
pattern (`examples/open-world-android`) extends directly; multiple
save slots just need multiple file paths, not a different mechanism.

## Mobile considerations

Menu-heavy UI needs real touch-target sizing (buttons large enough for
a thumb) — a design concern more than a technical one.

## Performance considerations

RPGs are typically among the cheapest genres to run — the real cost is
usually UI redraw/layout, not physics or rendering.

## Testing / Build / Export

Same `rai game *` pipeline as every other Godot-engine genre here.

## What OmniForge supports today / what's missing

Supported: the generic pipeline. Missing: dialogue, inventory, combat,
and save-slot systems — none implemented; this is the least-built-out
genre in this library relative to its own needs.

## Roadmap

1. Tilemap + top-down movement (shared with `2d-top-down.md`).
2. A data-driven dialogue system (`Resource`-based dialogue trees).
3. An inventory UI + item data. 4. Turn-based combat. 5. Multi-slot
save/load.

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-2d-rpg }
engine: { name: godot, version: "4.7" }
game_type: 2d
target_platforms: [android, windows]
main_scene: world/main.tscn
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game build android`.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
