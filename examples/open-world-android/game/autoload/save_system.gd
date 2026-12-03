extends Node
## Autoload singleton (registered in project.godot as "SaveSystem").
##
## Basic JSON save/load -- deliberately minimal (player position +
## mission state + a timestamp), matching the vertical slice's scope
## ("save and load basic progress if practical"), not a full save-slot
## or versioned-migration system.

const DEFAULT_SAVE_PATH := "user://savegame.json"

func save_game(data: Dictionary, path: String = DEFAULT_SAVE_PATH) -> bool:
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		push_warning("SaveSystem: could not open '%s' for writing" % path)
		return false
	file.store_string(JSON.stringify(data))
	file.close()
	return true

## Returns an empty Dictionary (not null) when no save file exists yet
## or it fails to parse -- callers check `.is_empty()` rather than a
## separate found/not-found flag.
func load_game(path: String = DEFAULT_SAVE_PATH) -> Dictionary:
	if not FileAccess.file_exists(path):
		return {}
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return {}
	var raw := file.get_as_text()
	file.close()
	var parsed: Variant = JSON.parse_string(raw)
	if parsed is Dictionary:
		return parsed
	return {}
