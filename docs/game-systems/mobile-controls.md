# Mobile controls

## Purpose

Touch-based movement, camera look, interact/jump buttons, and vehicle
throttle/brake/steer — real mobile input, not a keyboard/mouse scheme
awkwardly ported.

## Architecture

A `CanvasLayer` (`MobileHUD`) built procedurally (anchored `Control`
nodes, not a hand-authored `.tscn` layout — same reasoning as every
other scene in this project) that:

1. Owns a virtual joystick (a base + knob `Control` pair) handling
   `InputEventScreenTouch`/`InputEventScreenDrag` directly.
2. Treats any touch *outside* the joystick's rect as camera-look drag.
3. Writes everything into the `TouchInput` autoload singleton, which
   `player.gd`/`vehicle.gd` read from — the HUD never talks to
   gameplay scripts directly, and vice versa.

```
CanvasLayer (MobileHUD, layer = 10)
└── Control (root, full-rect, mouse_filter = IGNORE)
    ├── Label (objective text)
    ├── Control (joystick base) + Control (joystick knob)
    ├── Button (Interact) -> TouchInput.emit_interact()
    ├── Button (Jump) -> TouchInput.emit_jump()
    └── Control (vehicle_controls, hidden unless driving)
        ├── Button (Gas)
        └── Button (Brake)
```

## Dependencies

`TouchInput` autoload (see `docs/game-systems/player-controller.md`).

## Configuration

```yaml
input:
  touch_controls: true
  virtual_joystick: true
  camera_look_drag: true
```

Currently informational (declared intent) — not read by
`mobile_hud.gd` to conditionally enable/disable features; the HUD
always builds the full control set regardless of these flags. A real,
tracked gap.

## Implementation

Joystick drag handling:

```gdscript
func _handle_drag(event: InputEventScreenDrag) -> void:
    if event.index == _joystick_touch_index:
        var delta := (event.position - _joystick_origin).limit_length(JOYSTICK_RADIUS)
        _joystick_knob.position = _joystick_base.position + Vector2(JOYSTICK_RADIUS * 0.5, JOYSTICK_RADIUS * 0.5) + delta
        TouchInput.set_movement(delta / JOYSTICK_RADIUS)
    elif event.index == _look_touch_index:
        TouchInput.set_look_delta(event.relative * 0.01)
```

Vehicle controls are shown/hidden via `set_driving(bool)`, called when
`player.gd` emits `driving_state_changed`.

## Example

`examples/open-world-android/game/ui/mobile_hud.gd`.

## Testing

**Not run-verified on a real touchscreen or emulator.** This is the
single highest-risk unverified system in the whole example — touch
input handling has many real platform-specific edge cases (multi-touch
index reuse, coordinate systems) that only show up on a real device.

## Limitations

- Exact pixel layout untested on a real device/emulator screen.
- The `input:` config flags don't yet gate anything.
- No haptic feedback.
- Two simultaneous touches (one joystick, one look-drag) is the only
  multi-touch case handled — a third touch is ignored, not explicitly
  tested.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
If touch input seems "stuck" once tested on a real device, check that
`_joystick_touch_index`/`_look_touch_index` are correctly reset to
`-1` on every `InputEventScreenTouch` with `pressed = false` for that
index — a mismatched touch index is the most likely real bug class
here.
