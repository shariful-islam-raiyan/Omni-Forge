# Vehicle simulation

**Engine recommendation**: **Godot** for prototyping (its built-in
`VehicleBody3D` is arcade-grade, usable as a starting point — see
`examples/open-world-android/game/vehicle/vehicle.gd`); **Unreal**
(Chaos Vehicles) if real simulation-grade fidelity (tire slip curves,
telemetry-accurate suspension) is the actual goal — design-only
adapter in this ecosystem today, see
[ADR 0020](../decisions/0020-game-engine-selection.md).

## What this genre is

Distinguished from `racing.md` by fidelity goal: simulation games
prioritize physically-accurate handling (truck/train/flight/farming
sims) over arcade fun — the audience wants realism, not necessarily
competition.

## Core systems needed

| System | Notes |
|---|---|
| Vehicle physics | Needs real suspension/tire-friction modeling beyond Godot's built-in arcade defaults — `VehicleWheel3D`'s exposed `suspension_stiffness`/`friction_slip`/`damping` properties are a real starting point, not yet tuned for sim-grade feel in this repository's one reference vehicle |
| Cockpit/instrument UI | Speedometer, RPM gauge, etc. — not implemented |
| Camera | Often a selectable cockpit/chase/free camera — only chase exists in the reference |
| Physics-accurate environment | Terrain/road friction variation, weather effects on handling — not implemented |

## Assets needed

Detailed vehicle models with interior/cockpit detail (far more detailed
than an arcade racer needs), terrain.

## Mobile considerations

Simulation-depth controls (clutch, multi-gear shifting) are hard on
touchscreens — most mobile sims simplify controls relative to their PC
counterparts; decide this trade-off explicitly for your project.

## Performance considerations

Physics step accuracy (smaller timesteps, more substeps) costs more
CPU than an arcade racer's looser simulation — budget for this on
mobile specifically.

## Testing / Build / Export

Same `rai game *` pipeline.

## What OmniForge supports today / what's missing

Supported: the same base `VehicleBody3D` code as the racing genre.
Missing: everything sim-specific — tuned physics parameters, cockpit
UI, multi-vehicle-type support (truck vs. car vs. tractor each need
different tuning).

## Roadmap

1. Start from `vehicle.gd`'s base. 2. Tune `VehicleWheel3D` friction/
suspension parameters against reference real-world data for your
vehicle type. 3. Cockpit UI (speed/RPM/gear). 4. Terrain friction
variation.

## Example configuration

```yaml
schema: omniforge.dev/game-project/v1
metadata: { name: my-vehicle-sim }
engine: { name: godot, version: "4.7" }
game_type: 3d
target_platforms: [windows]
main_scene: world/main.tscn
physics:
  engine: godot-physics
  vehicle_physics: true
```

## Relevant `rai` commands

`rai game init`, `rai game validate`, `rai game build windows`.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
