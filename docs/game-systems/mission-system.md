# Mission system

## Purpose

Objective tracking, checkpoints, and completion/failure state for one
original mission ("Package Run").

## Architecture

A plain `Node` (not a `CharacterBody3D`/visual node — it holds state
and emits signals, nothing else) with an enum state machine and a
countdown timer, connected to two `Area3D` checkpoint triggers placed
by the world script.

```
Node (MissionManager, script: mission_manager.gd)
  state: enum { NOT_STARTED, PICKED_UP, COMPLETE, FAILED }
  signals: objective_updated(text), mission_completed, mission_failed(reason)
```

```
CityDistrict (city_district.gd)
├── MissionManager
├── MobileHUD
├── Area3D (pickup checkpoint) --body_entered--> mission_manager.on_pickup_entered()
└── Area3D (dropoff checkpoint) --body_entered--> mission_manager.on_dropoff_entered()
```

## Dependencies

None beyond Godot's own `Area3D` signal system. `city_district.gd`
wires `objective_updated` to `MobileHUD.set_objective_text` and
`mission_completed` to a save-game call.

## Configuration

`TIME_LIMIT_SEC = 180.0` is a constant in `mission_manager.gd`, not
exposed via `game.yaml`.

## Implementation

```gdscript
func on_pickup_entered() -> void:
    if state != State.NOT_STARTED:
        return
    state = State.PICKED_UP
    objective_updated.emit("Deliver the package (green marker).")

func _process(delta: float) -> void:
    if not _active:
        return
    _elapsed += delta
    if _elapsed > TIME_LIMIT_SEC:
        _fail("Ran out of time.")
```

## Example

`examples/open-world-android/game/mission/mission_manager.gd`, wired
in `world/city_district.gd::_place_mission_checkpoints`.

## Testing

Not run-verified (no Godot install). The real headless smoke test
(`game/tests/smoke_test.gd`) confirms `MissionManager` is present as a
child of the main scene, but does not exercise the state machine
itself — a real gap (nothing simulates entering a checkpoint without
the real engine running).

## Limitations

- One mission only, no mission *framework* (no mission list, no
  main-story/side-mission distinction).
- No failure beyond the timer (no "mission failed because you got too
  far away" or similar).
- Checkpoint positions are hardcoded in `city_district.gd`, not
  data-driven.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
If the mission never completes once tested, confirm the player's
`CharacterBody3D` is actually the `body` passed to `body_entered` (not
e.g. a sub-collision-shape owner) — this exact shape of bug is common
with `Area3D.body_entered` in Godot.
