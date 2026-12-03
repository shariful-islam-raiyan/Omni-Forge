# Racing

**Engine recommendation**: **Godot** — `VehicleBody3D`/`VehicleWheel3D`
(already used in `examples/open-world-android/game/vehicle/vehicle.gd`)
is a real, built-in arcade-vehicle-physics system. For simulation-grade
handling (tire slip curves, suspension telemetry), see
`vehicle-simulation.md` instead — Godot's built-in vehicle physics is
arcade-level, not a sim.

## What this genre is

Competitive driving on tracks/circuits — the core challenge is vehicle
feel and track design, not an explorable world.

## Core systems needed

| System | Notes |
|---|---|
| Vehicle controller | `VehicleBody3D` + 4 `VehicleWheel3D`s — real reference: `vehicle/vehicle.gd` (steering, engine force, braking) |
| Track | Spline-based or hand-placed road geometry with real collision — not implemented anywhere in this repository (the open-world example's roads are flat grid tiles, not a racing track) |
| Camera | Chase camera, often with speed-based FOV changes — the reference `vehicle.gd` has a basic `SpringArm3D` chase camera, no FOV effects |
| Lap/checkpoint timing | The genre's core scoring system — the open-world example's `Area3D` checkpoint pattern (`mission_manager.gd`) is directly reusable for lap checkpoints |
| AI opponents | Waypoint-following AI drivers — `npc/npc.gd`'s waypoint-loop pattern is a real starting point, though it drives a pedestrian capsule, not a `VehicleBody3D` |
| Audio | Engine pitch tied to RPM/speed — not implemented |

## Assets needed

Track geometry, car models, tire-skid/engine SFX.

## Mobile considerations

Touch steering (tilt or on-screen wheel/buttons) + throttle/brake —
`examples/open-world-android/game/ui/mobile_hud.gd`'s throttle/brake
buttons already exist for the one vehicle there; steering via the
movement joystick's X-axis is already wired in that same file.

## Performance considerations

Multiple AI vehicles + particle effects (dust/smoke) are the real cost
drivers at speed; track LOD matters more than in a slow-paced genre.

## Testing / Build / Export

Same `rai game *` pipeline.

## What OmniForge supports today / what's missing

Supported: real vehicle physics code (one car, reusable). Missing: an
actual track, lap timing, AI opponents, a race results/position system.

## Roadmap

1. Build a real looped track (not a flat grid). 2. Add lap-checkpoint
timing (reuse the mission checkpoint pattern). 3. AI opponent cars.
4. Position/results UI. 5. Engine audio tied to speed.

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-racing-game }
engine: { name: godot, version: "4.7" }
game_type: 3d
target_platforms: [android]
main_scene: track/main.tscn
physics:
  engine: godot-physics
  vehicle_physics: true
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game build android`.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
