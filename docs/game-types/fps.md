# First-person shooter (FPS)

**Engine recommendation**: **Godot** for an original indie-scoped FPS
(real adapter here); **Unreal** is the genre's historical benchmark
engine (its own FPS template, best-in-class netcode for competitive
shooters) if a real installation becomes available — design-only
adapter today, see [ADR 0020](../decisions/0020-game-engine-selection.md).

## What this genre is

First-person movement + aiming + shooting, usually combat-focused and
often multiplayer/competitive — precise input latency and hit
registration matter more here than in almost any other genre.

## Core systems needed

| System | Notes |
|---|---|
| Player controller | First-person `CharacterBody3D` (no third-person camera boom needed, unlike every other 3D example in this repository) — not implemented anywhere here yet |
| Weapon system | Raycast or projectile hit detection, ammo, reload — not implemented |
| Camera | Direct first-person (mouse-look on desktop; drag-look on mobile touch, the same mechanism `player.gd`'s `_apply_look` already uses, just applied to a first-person camera instead of a third-person boom) |
| Networking | Competitive FPS needs real client-side prediction/lag compensation — a hard, unimplemented problem; see `docs/game-systems/multiplayer-system.md` |
| Audio | Gunshot SFX, footsteps, directional audio cues (important for competitive play) |
| Animation | First-person arm/weapon animation (view-model) |

## Assets needed

Weapon models + animations, level geometry with FPS-appropriate scale
and sightlines, hit-impact VFX/audio.

## Mobile considerations

Touch-based aiming (drag-look) + a fire button is a real, solved
pattern (`mobile_hud.gd`'s drag-look already works this way); precision
aiming on a touchscreen is inherently harder than mouse/gamepad —
budget real playtesting for this, not just a working control scheme.

## Performance considerations

Low input-to-photon latency matters more than visual fidelity for
competitive FPS; prioritize frame-time consistency over peak visual
quality.

## Networking depth (if multiplayer)

This is the genre where networking quality is most visible to players
(hit registration feels wrong if lag compensation is off) — do not
treat this as an afterthought; see `docs/game-systems/multiplayer-system.md`.

## Testing / Build / Export

Same `rai game *` pipeline.

## What OmniForge supports today / what's missing

Supported: the generic pipeline, plus the drag-look camera mechanism
(reusable from third-person to first-person). Missing: everything
weapon/combat/networking-specific — no FPS content exists in this
repository yet.

## Roadmap

1. First-person camera (adapt `player.gd`'s look code, remove the
`SpringArm3D` boom). 2. Raycast weapon + hit detection. 3. A small test
level with real sightlines. 4. Networking (if multiplayer is a goal —
treat as its own major phase, not a late addition).

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-fps }
engine: { name: godot, version: "4.7" }
game_type: 3d
target_platforms: [windows, android]
main_scene: world/main.tscn
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game build windows`.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
