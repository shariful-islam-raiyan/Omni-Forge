# Save/load

## Purpose

Persist basic progress (player position, mission state, a timestamp)
to disk and restore it on next launch.

## Architecture

A real autoload singleton (`SaveSystem`) wrapping Godot's
`FileAccess` + `JSON` — plain JSON, not Godot's binary
`ResourceSaver` format, chosen for human-readability and because
nothing here needs Godot-specific resource serialization.

```
res://autoload/save_system.gd  (autoload: "SaveSystem")
  save_game(data: Dictionary, path: String = "user://savegame.json") -> bool
  load_game(path: String = "user://savegame.json") -> Dictionary
```

`user://` is Godot's real, documented per-platform writable-data path
(resolves to the app's private storage on Android) — not a custom path
scheme.

## Dependencies

None beyond Godot's built-in `FileAccess`/`JSON` classes.

## Configuration

Not exposed via `game.yaml`. The save path is a function default
parameter, overridable per call (e.g. for multiple save slots, though
nothing in this repository uses more than one slot).

## Implementation

```gdscript
func save_game(data: Dictionary, path: String = DEFAULT_SAVE_PATH) -> bool:
    var file := FileAccess.open(path, FileAccess.WRITE)
    if file == null:
        push_warning("SaveSystem: could not open '%s' for writing" % path)
        return false
    file.store_string(JSON.stringify(data))
    file.close()
    return true

func load_game(path: String = DEFAULT_SAVE_PATH) -> Dictionary:
    if not FileAccess.file_exists(path):
        return {}
    # ...parses and returns {} on any failure, never null...
```

Called from `city_district.gd`:

```gdscript
func _on_mission_completed() -> void:
    SaveSystem.save_game({
        "player_position": [player.position.x, player.position.y, player.position.z],
        "mission_state": mission_manager.state,
        "saved_at": Time.get_unix_time_from_system(),
    })
```

## Example

`examples/open-world-android/game/autoload/save_system.gd`,
`world/city_district.gd::_on_mission_completed`/`_load_save_if_present`.

## Testing

Not run-verified (no Godot install). The JSON read/write logic is
simple enough that the real risk is elsewhere (e.g. whether `user://`
resolves and is writable on a real Android device) — exactly the kind
of thing that needs a real device test, not just code review.

## Limitations

- One save slot only.
- Saves only on mission completion, not periodically or on pause.
- No save versioning/migration — a future schema change to the saved
  `Dictionary`'s shape would need explicit handling, none exists.

## Troubleshooting

See [`docs/game-development/troubleshooting.md`](../game-development/troubleshooting.md).
If a save never appears to persist once tested, confirm `user://`'s
real resolved path on that platform (`OS.get_user_data_dir()`) and
that the app actually has write permission there (should be automatic
on Android for app-private storage, but unverified here).
