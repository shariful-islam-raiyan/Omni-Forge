# Camera system

## Purpose

A third-person camera that follows the player (or, while driving, the
vehicle) and supports touch-drag look.

## Architecture

A `SpringArm3D` boom (which automatically pulls the camera closer if
something occludes the view — a real, built-in Godot collision-avoidance
behavior, not custom code) mounted on a pivot `Node3D`, itself a child
of the controlled body. Look input rotates the pivot (yaw) and the
`SpringArm3D` (pitch, clamped).

```
Node3D (camera pivot)
└── SpringArm3D (spring_length = 5.0)
    └── Camera3D
```

The vehicle has its own, separate instance of this same pattern
(`vehicle.gd::_build_camera`) rather than sharing one camera node
across player/vehicle — each owns and activates/deactivates its own
`Camera3D` (`current = true/false`) on enter/exit.

## Dependencies

`TouchInput.consume_look_delta()` — accumulated drag-look input,
cleared on read so it doesn't double-apply across frames.

## Configuration

Not exposed via `game.yaml`. Pitch clamp (`CAMERA_PITCH_MIN/MAX`) and
spring length are constants in `player.gd`/`vehicle.gd`.

## Implementation

```gdscript
func _apply_look(_delta: float) -> void:
    var look := TouchInput.consume_look_delta()
    if look == Vector2.ZERO:
        return
    rotation.y -= look.x
    _spring_arm.rotation_degrees.x = clampf(
        _spring_arm.rotation_degrees.x - look.y, CAMERA_PITCH_MIN, CAMERA_PITCH_MAX
    )
```

## Example

`examples/open-world-android/game/player/player.gd` (`_apply_look`,
`_build_camera_rig`) and `vehicle/vehicle.gd` (`_build_camera`).

## Testing

Not run-verified (Godot not installed this session).

## Limitations

- No camera collision avoidance beyond `SpringArm3D`'s built-in
  shape-cast pull-in — no custom logic for e.g. not clipping through
  buildings at extreme angles.
- No FOV effects (e.g. speed-based FOV widening for vehicles).
- Switching between player and vehicle cameras is a hard cut (no
  transition/interpolation).

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
If the camera clips into geometry once tested in a real editor,
increase `SpringArm3D`'s margin or shorten `spring_length`.
