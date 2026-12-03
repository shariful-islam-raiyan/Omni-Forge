# Vehicle system

## Purpose

One drivable vehicle: steering, acceleration, braking, and letting the
player enter/exit it.

## Architecture

Godot's real, built-in `VehicleBody3D`/`VehicleWheel3D` arcade vehicle
physics (not a custom physics implementation):

```
VehicleBody3D (Vehicle, script: vehicle.gd, group: "vehicle")
├── CollisionShape3D (BoxShape3D, body)
├── MeshInstance3D (BoxMesh, body)
├── VehicleWheel3D x4 (wheel_fl/fr/rl/rr)
│   └── MeshInstance3D (CylinderMesh, per wheel)
├── SpringArm3D (chase camera)
│   └── Camera3D
└── Node3D (exit_marker — where the player reappears on exit)
```

Front wheels (`fl`/`fr`) have `use_as_steering = true`; all four have
`use_as_traction = true`.

## Dependencies

`TouchInput.throttle`/`.brake`/`.steer` (written by
`ui/mobile_hud.gd`'s Gas/Brake buttons and the movement joystick's
X-axis while driving).

## Configuration

Not exposed via `game.yaml` beyond `physics.vehicle_physics: true`
(informational today — not read by the adapter to change behavior).
`MAX_ENGINE_FORCE`/`MAX_BRAKE_FORCE`/`MAX_STEER_RADIANS` are constants
in `vehicle.gd`.

## Implementation

```gdscript
func _physics_process(_delta: float) -> void:
    if _driver == null:
        return
    var throttle := TouchInput.throttle
    # ...desktop keyboard fallback omitted...
    engine_force = throttle * MAX_ENGINE_FORCE
    brake = MAX_BRAKE_FORCE if brake_input > 0.0 else 0.0
    steering = steer_input * MAX_STEER_RADIANS
```

Enter/exit (`player.gd` calls these):

```gdscript
func enter(driver: Node3D) -> void:
    _driver = driver
    _camera.current = true

func exit() -> void:
    _driver = null
    _camera.current = false
    engine_force = 0.0
    brake = MAX_BRAKE_FORCE
```

## Example

`examples/open-world-android/game/vehicle/vehicle.gd`.

## Testing

Not run-verified. The physics tuning (`MAX_ENGINE_FORCE` etc.) has
never been driven in a real editor — treat the current numbers as a
reasonable first guess, not a tuned result.

## Limitations

- One vehicle type only (car) — no motorcycles/trucks/boats/aircraft.
- No damage model, no gear system.
- No AI-driven traffic vehicles (`game.yaml`'s `traffic_vehicle_cap: 1`
  refers to this one player vehicle, not AI traffic).
- Braking while stationary and reversing are not distinguished (no
  reverse gear logic — negative throttle just applies reverse engine
  force, which `VehicleBody3D` handles natively, but this hasn't been
  tested).

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md)
and [`docs/game-types/racing.md`](../game-types/racing.md)/[`vehicle-simulation.md`](../game-types/vehicle-simulation.md)
for genre-level guidance on tuning `VehicleWheel3D` further.
