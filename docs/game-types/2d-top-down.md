# 2D top-down

**Engine recommendation**: **Godot** — its `TileMapLayer`/tileset
editor and built-in `CharacterBody2D` are purpose-built for top-down
movement and level authoring. (Currently Blocked on this machine —
not installed; Bevy is a viable fallback with community tilemap crates
like `bevy_ecs_tilemap`, not yet integrated here.)

## What this genre is

Movement on a 2D plane viewed from above (or an angled "2.5D" view):
classic RPGs, twin-stick shooters, stealth games, Zelda-likes.

## Core systems needed

| System | Notes |
|---|---|
| Player controller | 4-/8-directional or free-aim movement, usually `CharacterBody2D.move_and_slide()` in Godot |
| Camera | Fixed-angle top-down camera, often with a "look-ahead" offset toward movement/aim direction |
| Physics | 2D collision for walls/obstacles; often simpler than platformer physics (no gravity) |
| Input | Dual-stick (move + aim) on mobile is the hard part — see `mobile-controls.md` |
| Audio | Footsteps, ambient, combat SFX |
| Animation | 4/8-directional sprite sets or a top-down skeletal rig |

## Assets needed

Tilesets (walls/floors/props), character sprite sheets per direction,
a tileset collision layer. None exist in this repository yet for this
genre.

## AI

Enemy pathfinding on a 2D navmesh/grid — Godot's `NavigationServer2D`
is the real, built-in tool; not yet used anywhere in this repository.

## Networking

Common for twin-stick/stealth co-op; Godot's high-level multiplayer API
(`MultiplayerAPI`) is the real, built-in starting point — see
`docs/game-systems/multiplayer-system.md`.

## Save/load

Same JSON-via-`FileAccess` pattern as `examples/open-world-android`'s
`save_system.gd` — directly reusable, 2D vs 3D makes no difference here.

## Mobile considerations

Dual virtual joysticks (move + aim) are the genre's hardest mobile-UI
problem; `examples/open-world-android/game/ui/mobile_hud.gd`'s single-
joystick pattern is a real starting point to extend to two.

## Performance considerations

Tile-based rendering is cheap; large numbers of enemies with per-frame
pathfinding are the usual real cost driver.

## Testing / Build / Export

Identical mechanism to every other Godot-engine genre in this
ecosystem — `rai game validate`/`build android`/`build windows`/`test`
— genre doesn't change the adapter, only the content.

## What OmniForge supports today / what's missing

Supported: the full `rai game *` pipeline, generically. Missing: any
actual top-down starter content — none exists in this repository yet.

## Roadmap

1. A tileset + collision layer. 2. 8-directional player movement +
animation. 3. A simple enemy with `NavigationAgent2D` pathfinding.
4. Dual-joystick mobile controls. 5. Save/load.

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-top-down-game }
engine: { name: godot, version: "4.7" }
game_type: 2d
target_platforms: [android]
main_scene: world/main.tscn
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game doctor`, `rai game
build android`.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
No top-down-specific issues are documented yet since no starter exists.
