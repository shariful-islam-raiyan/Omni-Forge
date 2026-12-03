# Simulation (general)

For vehicle-specific simulation, see
[`vehicle-simulation.md`](vehicle-simulation.md); this guide covers
life/management/systems simulation more broadly (farming sims, tycoon
games, ecosystem sims).

**Engine recommendation**: Depends on scale — **Bevy** for simulations
with many interacting entities (ECS fits naturally); **Godot** for
simulations centered on a smaller cast with richer individual behavior
and UI (closer to `2d-rpg.md`'s needs).

## What this genre is

Systems-driven gameplay where the core loop is "manage/observe a
simulated system over time" rather than direct action — farming,
business tycoons, ecosystems, life sims.

## Core systems needed

| System | Notes |
|---|---|
| Simulation tick/time system | Often decoupled from real-time frame rate (a "game day" might be seconds or minutes) — not implemented anywhere here; see `docs/game-systems/day-night-cycle.md` for the closest existing concept (none implemented) |
| Entity state + interactions | Crops growing, animals needing care, business metrics changing — the genre's core content, entirely project-specific |
| UI | Usually heavy — stat panels, management screens |
| Save/load | Needs to persist simulation state accurately, including however time/growth is tracked |

## Assets needed

Highly project-specific — farming sims need crop/animal art, tycoon
games need building/UI art.

## AI

Usually need-based entity behavior rather than combat AI (see
`city-builder.md`'s citizen note — the same pattern applies).

## Networking

Rare except for specific sub-genres (co-op farming sims); treat as
optional.

## Mobile considerations

Simulation games are one of the few genres well-suited to simple tap-
based mobile controls rather than joysticks — a real, different
control scheme from the movement-heavy genres in this library.

## Performance considerations

Simulation tick cost scales with entity count and interaction
complexity, not rendering — profile the simulation loop itself, not
just frame rendering.

## Testing / Build / Export

Same `rai game *` pipeline.

## What OmniForge supports today / what's missing

Supported: the generic pipeline for either engine. Missing: any
simulation-specific tick system or entity-state model — entirely
project-specific content that doesn't exist as a reusable module yet.

## Roadmap

1. Define the core simulated loop on paper before writing code (what
updates, how often, what the player observes/controls). 2. Build the
smallest possible version of that loop. 3. Add UI to observe/control
it. 4. Save/load the simulation state.

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-simulation-game }
engine: { name: godot, version: "4.7" }
game_type: 2d
target_platforms: [android]
main_scene: world/main.tscn
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game build android`.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
