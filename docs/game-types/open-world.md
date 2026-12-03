# Open-world (general, non-GTA-specific)

For the GTA-inspired specialization of this genre, see
[`gta-style-open-world.md`](gta-style-open-world.md) — that guide has
the deep, staged roadmap; this one covers what's common to *any*
open-world game (exploration-focused, survival, fantasy, sci-fi, etc.).

**Engine recommendation**: **Godot**, same reasoning as the GTA guide
— see [ADR 0020](../decisions/0020-game-engine-selection.md).

## What this genre is

A large, continuously (or near-continuously) explorable 3D space,
distinguished from `3d-action-adventure.md` mainly by scale and by
needing real streaming/world-management systems once the space gets
big enough that loading it all at once stops being viable.

## Core systems needed

| System | Notes |
|---|---|
| World streaming | The genre-defining system — see `docs/game-systems/world-streaming.md` and `docs/game-development/open-world-architecture.md`. A real sector-visibility pattern exists in `examples/open-world-android` |
| Player controller + camera | Shared with every 3D genre here — `examples/open-world-android/game/player/player.gd` |
| NPC population management | Caps/budgets, not unlimited spawning — `game.yaml`'s `npc_population_cap` |
| Save/load | More complex than a linear game's — needs to persist world state (which areas are "done", not just player stats) |
| Fast travel / map / GPS | Not implemented anywhere in this repository |

## Assets needed

Scales with world size; budget asset-streaming and memory early (see
`docs/game-systems/world-streaming.md`) rather than after the world is
already too big to profile easily.

## AI

NPC population at open-world scale needs real budgets (a cap, not
"spawn everything") — `game.yaml`'s `npc_population_cap`/
`traffic_vehicle_cap` exist precisely for this.

## Networking

Open-world co-op/MMO is a much harder networking problem than most
other genres (world-state sync at scale) — see
`docs/game-systems/multiplayer-system.md`; not attempted here.

## Mobile considerations

Open-world games are the genre most likely to hit mobile thermal/
memory limits — see `docs/game-development/mobile-optimization.md`.
No real device measurement exists yet for this repository's own
example.

## Performance considerations

The central open-world performance question is "how much of the world
is active at once" — answer it explicitly (as `game.yaml`'s
`world.max_active_sectors` does) rather than letting it be implicit.

## Testing / Build / Export

Same `rai game *` pipeline; world-streaming correctness (no visible
pop-in, no missing collision at sector boundaries) needs manual
in-editor testing, not just `rai game validate`.

## What OmniForge supports today / what's missing

Supported: the schema's `world:` block, a real (if simple) sector-
visibility pattern. Missing: true background-loading streaming, fast
travel, a map/minimap, world-state persistence beyond one save slot.

## Roadmap

See `gta-style-open-world.md`'s staged roadmap — identical shape,
minus the GTA-specific gameplay systems (wanted level, vehicles-as-
core-mechanic, etc.).

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-open-world-game }
engine: { name: godot, version: "4.7" }
game_type: open-world-3d
target_platforms: [android]
main_scene: world/main.tscn
world:
  streaming: sector-based
  sector_size_m: 50
  max_active_sectors: 9
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game build android`.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
