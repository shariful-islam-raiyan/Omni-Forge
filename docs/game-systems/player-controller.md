# Player controller

## Purpose

Third-person character movement: walking, running, jumping, and
interacting with the world (including entering a vehicle).

## Architecture

A `CharacterBody3D` with its collision/mesh built procedurally in
`_ready()` rather than hand-authored into the `.tscn` resource tree —
this project's convention for every gameplay scene (see
`examples/open-world-android/README.md` for why: it's far less
error-prone to author correct GDScript than a hand-written `.tscn`
resource graph without a real editor to verify it against).

```
CharacterBody3D (Player, script: player.gd)
├── CollisionShape3D (CapsuleShape3D, built in code)
├── MeshInstance3D (CapsuleMesh, built in code)
├── Node3D (camera pivot)
│   └── SpringArm3D
│       └── Camera3D
└── Area3D (interact_area, SphereShape3D)
```

## Dependencies

- `TouchInput` autoload singleton (`autoload/touch_input.gd`) — the
  single source of truth for movement/look/interact/jump input,
  written to by `ui/mobile_hud.gd` and read by `player.gd`. Decoupling
  input from the controller this way means the same movement code
  works with touch, or (via the built-in `ui_left/right/up/down`
  actions) a keyboard, with zero branching in `player.gd` itself.

## Configuration

Not currently exposed through `game.yaml` — movement speed/jump
height are constants in `player.gd` (`WALK_SPEED`, `RUN_SPEED`,
`JUMP_VELOCITY`). Making these project-configurable is a real, tracked
gap, not an oversight.

## Implementation

Real source: `examples/open-world-android/game/player/player.gd`.
Key excerpt (movement + run-speed threshold):

```gdscript
var move_input: Vector2 = TouchInput.movement
if move_input == Vector2.ZERO:
    move_input = Input.get_vector("ui_left", "ui_right", "ui_up", "ui_down")

var speed := RUN_SPEED if move_input.length() > 0.8 else WALK_SPEED
velocity.x = wish_dir.x * speed
velocity.z = wish_dir.z * speed
```

Run speed is a function of *how far* the virtual joystick is pushed,
not a separate run button — joystick deflection past 0.8 triggers run.

## Example

See `examples/open-world-android` end to end; there is no standalone
player-controller-only example.

## Testing

**Not run-verified** — Godot is not installed on this development
machine (see [ADR 0020](../decisions/0020-game-engine-selection.md)).
The code is real GDScript, reviewed, but has never executed in a real
engine in this session.

## Limitations

- No animation state machine (the capsule doesn't visually change
  between idle/walk/run/jump).
- No crouch/climb/swim.
- Jump has no buffering/coyote-time tuning.
- Movement constants are not configurable without editing the script.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
If movement feels wrong once actually run in-editor, check
`WALK_SPEED`/`RUN_SPEED`/`JUMP_VELOCITY` in `player.gd` first — they
were chosen by inspection, not real playtesting.
