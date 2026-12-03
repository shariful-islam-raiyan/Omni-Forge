extends SceneTree
## A real, minimal headless smoke test: loads and instantiates the main
## scene and confirms its required child nodes exist, then exits 0/1.
## Run via `godot --headless --path . --script tests/smoke_test.gd`
## (also wired as this project's `test.command` in game.yaml, so
## `rai game test` runs exactly this). Not run-verified in this session
## -- Godot is not installed on this development machine; see
## docs/decisions/0020-game-engine-selection.md.

func _initialize() -> void:
	var packed: PackedScene = load("res://world/city_district.tscn")
	if packed == null:
		print("FAIL: could not load world/city_district.tscn")
		quit(1)
		return

	var instance: Node = packed.instantiate()
	if instance == null:
		print("FAIL: could not instantiate the main scene")
		quit(1)
		return

	var required_children := ["MissionManager", "MobileHUD"]
	for name in required_children:
		if instance.get_node_or_null(name) == null:
			print("FAIL: main scene is missing required child node '%s'" % name)
			instance.free()
			quit(1)
			return

	instance.free()
	print("PASS: main scene loads and has every required child node")
	quit(0)
